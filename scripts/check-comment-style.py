#!/usr/bin/env python3
"""Checks, and optionally repairs, the mechanical comment and layout rules for Rust files.

Rules checked:
  1. Every struct, enum, impl, fn and #[cfg(test)] is preceded by a decorator line of "- " pairs ending at column 120.
     The first fn inside an impl is exempt.
  2. Every comment paragraph is filled greedily to column 120.
  3. No comment sentence is longer than 30 words.
  4. No two use statements of one file, indent and visibility start with the same path prefix.

Usage:
  scripts/check-comment-style.py         report violations and exit 1 when there are any
  scripts/check-comment-style.py --fix   repair rules 1 and 2 in place, then report

A code span in backticks counts as one word.
Lists, tables, headings and code blocks inside comments are never reflowed.
"""
import pathlib
import re
import subprocess
import sys

WIDTH = 120
HARD_LIMIT = 30

COMMENT = re.compile(r"^(\s*)(//[/!]?)(?: (.*))?$")
DECORATOR = re.compile(r"^\s*// (- )*-$")
ITEM = re.compile(r"^(\s*)(?:pub(?:\([a-z]+\))? )?(?:const )?(?:unsafe )?(struct|enum|impl|fn)\b")
CFG_TEST = re.compile(r"^(\s*)#\[cfg\(test\)\]\s*$")
USE = re.compile(r"^(\s*)(pub(?:\([a-z]+\))? )?use ([A-Za-z_][A-Za-z0-9_]*)::")
ATTRIBUTE = re.compile(r"^\s*(?:\$\(#\[|#\[)")
SPECIAL = re.compile(r"^(?:[-*|#`]|\d+[.)] |\s)")


def decorator_line(indent):
    """Returns the decorator for an indent: '// ' plus '- ' pairs, ending with '-' at column WIDTH."""
    return indent + ("// " + "- " * WIDTH)[: WIDTH - len(indent)]


def block_start(lines, index):
    """Returns the first line of the attribute and doc-comment block above an item line."""
    start = index
    while start > 0 and (ATTRIBUTE.match(lines[start - 1]) or lines[start - 1].lstrip().startswith("///")):
        start -= 1
    return start


def find_decorator_gaps(lines):
    """Returns the indexes of block starts that need a decorator."""
    gaps = []
    seen = set()
    impls = []  # stack of [indent, seen_fn]
    for index, line in enumerate(lines):
        stripped = line.lstrip()
        while impls and stripped.startswith("}") and len(line) - len(stripped) == impls[-1][0]:
            impls.pop()
        match = ITEM.match(line) or CFG_TEST.match(line)
        if not match:
            continue
        indent = len(match.group(1))
        kind = match.group(2) if match.re is ITEM else "cfg"
        exempt = False
        if kind == "fn" and impls and indent == impls[-1][0] + 4 and not impls[-1][1]:
            impls[-1][1] = True
            exempt = True
        if kind == "impl":
            impls.append([indent, False])
        start = block_start(lines, index)
        if exempt or start in seen:
            continue
        seen.add(start)
        if not (start > 0 and DECORATOR.match(lines[start - 1])):
            gaps.append((start, match.group(1)))
    return gaps


def find_repeated_prefixes(lines):
    """Returns (line index, prefix) for each use statement that repeats an earlier prefix in its file."""
    seen, repeats = set(), []
    for index, line in enumerate(lines):
        match = USE.match(line)
        if not match:
            continue
        key = (match.group(1), match.group(2) or "", match.group(3))
        if key in seen:
            repeats.append((index, match.group(3)))
        seen.add(key)
    return repeats


def insert_decorators(lines):
    """Adds every missing decorator, with a blank line before it where one is needed."""
    for start, indent in reversed(find_decorator_gaps(lines)):
        block = [decorator_line(indent)]
        previous = lines[start - 1] if start > 0 else ""
        if previous.strip() and not previous.rstrip().endswith("{"):
            block.insert(0, "")
        lines[start:start] = block
    return lines


def paragraphs(lines):
    """Yields (first, last, indent, prefix, words) for each reflowable run of comment lines."""
    run = []

    def flush():
        if run:
            first = run[0][0]
            texts = [text for _, _, _, text in run]
            indent, prefix = run[0][1], run[0][2]
            if not any(SPECIAL.match(text) for text in texts):
                yield first, run[-1][0], indent, prefix, " ".join(texts).split()

    for number, line in enumerate(lines):
        match = COMMENT.match(line)
        text = match.group(3) if match else None
        usable = match is not None and text and not DECORATOR.match(line)
        same = usable and run and run[0][1:3] == (match.group(1), match.group(2))
        if usable and (not run or same):
            run.append((number, match.group(1), match.group(2), text))
            continue
        yield from flush()
        run.clear()
        if usable:
            run.append((number, match.group(1), match.group(2), text))
    yield from flush()


def fill(indent, prefix, words):
    """Fills words greedily so that no line is longer than WIDTH."""
    limit = WIDTH - len(indent) - len(prefix) - 1
    out, current = [], ""
    for word in words:
        if current and len(current) + 1 + len(word) > limit:
            out.append(f"{indent}{prefix} {current}")
            current = word
        else:
            current = f"{current} {word}" if current else word
    out.append(f"{indent}{prefix} {current}")
    return out


def reflow(lines):
    """Rewrites every reflowable paragraph, working from the bottom so that indexes stay valid."""
    for first, last, indent, prefix, words in reversed(list(paragraphs(lines))):
        lines[first : last + 1] = fill(indent, prefix, words)
    return lines


def sentences(text):
    """Splits prose into sentences, keeping code spans whole."""
    text = re.sub(r"`[^`]*`", "CODE", text)
    return [s for s in re.split(r"(?<=[.!?:])\s+(?=[A-Z])", text) if s.strip()]


def main():
    fix = "--fix" in sys.argv[1:]
    root = pathlib.Path(__file__).resolve().parent.parent
    names = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "*.rs"],
        cwd=root, capture_output=True, text=True, check=True,
    ).stdout.split()
    failures = 0
    for name in names:
        path = root / name
        original = path.read_text(encoding="utf-8").split("\n")
        lines = list(original)
        if fix:
            lines = reflow(insert_decorators(lines))
            if lines != original:
                path.write_text("\n".join(lines), encoding="utf-8")
        else:
            for start, _ in find_decorator_gaps(lines):
                failures += 1
                print(f"{name}:{start + 1}: missing decorator line", file=sys.stderr)
            for index, prefix in find_repeated_prefixes(lines):
                failures += 1
                print(f"{name}:{index + 1}: use statement repeats the prefix {prefix}::", file=sys.stderr)
            if reflow(list(lines)) != lines:
                failures += 1
                print(f"{name}: comment paragraphs are not filled to column {WIDTH}", file=sys.stderr)
        for first, _, _, _, words in paragraphs(lines):
            for sentence in sentences(" ".join(words)):
                count = len(sentence.split())
                if count > HARD_LIMIT:
                    failures += 1
                    print(f"{name}:{first + 1}: {count} words: {sentence[:70]}...", file=sys.stderr)
    if failures:
        sys.exit(1)
    print("check-comment-style: ok")


main()

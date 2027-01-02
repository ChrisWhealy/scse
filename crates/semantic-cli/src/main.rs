//! The `semantic` command line tool.
//!
//! No command is implemented yet. The tool exits with a failure status so that no script mistakes it for a working
//! engine.

use std::process::ExitCode;

/// Exit status that reports "command not implemented".
const EXIT_NOT_IMPLEMENTED: u8 = 2;

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
fn main() -> ExitCode {
    eprintln!("semantic: commands have not been implemented yet (specification v1.6, stage S0)");
    ExitCode::from(EXIT_NOT_IMPLEMENTED)
}

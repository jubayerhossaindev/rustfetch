//! Binary entry point: parse args, run pipeline, map exit code.
//! Only argument handling and exit codes live here (architecture rule).

use std::io::Write;

fn main() {
    // Panics inside detectors are caught per-module (NFR-01); anything that
    // still escapes is reported without a backtrace storm.
    std::panic::set_hook(Box::new(|info| {
        let _ = writeln!(std::io::stderr(), "internal error: {info}");
    }));

    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    let code = rustfetch::run(&args, &mut stdout, &mut stderr);
    let _ = stdout.flush();
    std::process::exit(code);
}

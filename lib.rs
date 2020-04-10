//! cloudpipe-rust: a CloudPipe plugin in Rust.
//!
//! CloudPipe (eriknovak98) calls plugins as
//! processes: config on stdin, one JSON line with
//! the result on stdout. No shared memory, no
//! protocol versioning — a Rust binary is just a
//! job with a better exit status.

use std::io::{self, Read, Write};
use std::process::exit;

/// Plugin entry point. Reads the whole stdin as the
//! job payload and writes exactly one JSON line.
pub fn run(input: &str) -> Result<String, String> {
    if input.trim().is_empty() {
        return Err("empty payload".into());
    }
    // v1: echo a size report. The real plugin
    //! checksums the payload with rustcore.
    let bytes = input.len();
    Ok(format!(
        "{{\"status\":\"ok\",\"bytes\":{}}}",
        bytes
    ))
}

fn main() {
    let mut input = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut input) {
        eprintln!("cloudpipe-rust: stdin: {}", e);
        exit(2);
    }
    match run(&input) {
        Ok(line) => {
            let mut out = io::stdout();
            let _ = writeln!(out, "{}", line);
        }
        Err(e) => {
            eprintln!("cloudpipe-rust: {}", e);
            exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_bytes() {
        let out = run("hello cloudpipe").unwrap();
        assert!(out.contains("\"bytes\":15"));
        assert!(run("").is_err());
    }
}

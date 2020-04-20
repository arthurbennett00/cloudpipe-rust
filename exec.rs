//! How a CloudPipe shell job invokes this plugin,
//! and the Go-side equivalent for reference.

/// Example pipe.yaml job (the actual file lives in
//! the pipeline repo):
///
/// ```yaml
/// jobs:
///   - name: checksum
///     script: |
///       cat payload.bin | ./cloudpipe-rust > report.json
///       [ "$(jq -r .status report.json)" = "ok" ]
///     timeout: 5m
/// ```
///
/// Exit codes from the plugin:
///   0  ok
///   1  plugin error (job fails)
///   2  bad input (config error, job skipped)

use std::process::Command;

/// The Go wrapper does the same via
/// exec.Command("./cloudpipe-rust") with the
//! payload on Stdin — see cloudpipe-plugins.
pub fn spawn_plugin(path: &str, payload: &str) -> Result<String, String> {
    use std::io::Write;
    let mut child = Command::new(path)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn: {}", e))?;

    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or("no stdin")?;
        stdin
            .write_all(payload.as_bytes())
            .map_err(|e| format!("write: {}", e))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("wait: {}", e))?;
    if !output.status.success() {
        return Err(format!(
            "plugin exited: {}",
            output.status
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

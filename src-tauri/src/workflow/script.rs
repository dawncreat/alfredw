use anyhow::Result;
use std::path::Path;
use std::process::Command;

/// Runs a workflow script and returns stdout. The query is exposed the way
/// Alfred does it: as `argv[1]`, as the env var `query`, and by replacing a
/// literal `{query}` in the script body.
pub fn run(language: &str, script: &str, query: &str, workflow_dir: &Path) -> Result<String> {
    let body = script.replace("{query}", &query.replace('"', "\\\""));
    let ext = match language {
        "powershell" => "ps1",
        "cmd" => "bat",
        "bash" => "sh",
        "python" => "py",
        "node" => "js",
        other => return Err(anyhow::anyhow!("unsupported script language: {other}")),
    };
    let tmp = std::env::temp_dir().join(format!("alfredw-{}.{ext}", uuid::Uuid::new_v4()));
    std::fs::write(&tmp, &body)?;

    let mut cmd = match language {
        "powershell" => {
            let mut c = if cfg!(windows) {
                Command::new("powershell")
            } else {
                Command::new("pwsh")
            };
            c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
                .arg(&tmp);
            c
        }
        "cmd" => {
            let mut c = Command::new(if cfg!(windows) { "cmd" } else { "sh" });
            if cfg!(windows) {
                c.arg("/C").arg(&tmp);
            } else {
                c.arg(&tmp);
            }
            c
        }
        "bash" => {
            let mut c = Command::new(if cfg!(windows) { "bash" } else { "sh" });
            c.arg(&tmp);
            c
        }
        "python" => {
            let mut c = Command::new(if cfg!(windows) { "python" } else { "python3" });
            c.arg(&tmp);
            c
        }
        "node" => {
            let mut c = Command::new("node");
            c.arg(&tmp);
            c
        }
        _ => unreachable!(),
    };

    cmd.arg(query)
        .env("query", query)
        .env("alfredw_workflow_dir", workflow_dir)
        .current_dir(if workflow_dir.exists() {
            workflow_dir
        } else {
            Path::new(".")
        });

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let output = cmd.output();
    let _ = std::fs::remove_file(&tmp);
    let output = output?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow::anyhow!("script failed: {stderr}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn runs_shell_script_with_query() {
        let out = run("bash", "echo \"hello {query}\"", "world", Path::new("/tmp")).unwrap();
        assert_eq!(out.trim(), "hello world");
    }

    #[test]
    #[cfg(unix)]
    fn exposes_query_env_var() {
        let out = run("bash", "echo \"env=$query\"", "abc", Path::new("/tmp")).unwrap();
        assert_eq!(out.trim(), "env=abc");
    }
}

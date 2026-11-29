use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

#[test]
fn test_e2e_help_preserves_newlines_and_blank_lines_in_bash() {
    let tmp_dir = std::env::temp_dir().join(format!(
        "tome-e2e-help-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).unwrap();

    let script_path = tmp_dir.join("demo");
    fs::write(
        &script_path,
        "#!/bin/sh\n# SUMMARY: demo\n# START HELP\n# Usage: demo <arg>\n#\n# Options:\n#   --flag   does a thing\n# END HELP\necho run\n",
    )
    .unwrap();
    let mut perms = fs::metadata(&script_path).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&script_path, perms).unwrap();

    let tome_output = tome::execute(vec![
        "tome".to_string(),
        "command-execute".to_string(),
        tmp_dir.to_string_lossy().into_owned(),
        "-s".to_string(),
        "bash".to_string(),
        "--".to_string(),
        "help".to_string(),
        "demo".to_string(),
    ])
    .unwrap();

    // Evaluate with unquoted `eval \`...\`` in bash, matching the wrapper in init.rs,
    // without spawning the target binary directly (which fails under cross-compilation).
    let mut child = Command::new("bash")
        .arg("-c")
        .arg("eval `cat`")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn bash");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(tome_output.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();

    let _ = fs::remove_dir_all(&tmp_dir);

    assert!(
        output.status.success(),
        "bash exited with {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout,
        "demo: demo\nUsage: demo <arg>\n\nOptions:\n --flag does a thing\n\n"
    );
}

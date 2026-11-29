use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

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

    let tome_bin = env!("CARGO_BIN_EXE_tome");
    let cmd = format!(
        "eval \"$({} init tt '{}' bash)\" && tt help demo",
        tome_bin,
        tmp_dir.display()
    );
    let output = Command::new("bash")
        .arg("-c")
        .arg(&cmd)
        .output()
        .expect("failed to execute bash");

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

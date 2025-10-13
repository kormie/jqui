use std::process::Command;

#[test]
fn test_jq_installation() {
    // Ensure jq is installed
    let output = Command::new("jq")
        .arg("--version")
        .output()
        .expect("Failed to execute jq");

    assert!(output.status.success(), "jq should be installed");
}

#[test]
fn test_cli_help() {
    let output = Command::new("cargo")
        .args(["run", "--", "--help"])
        .output()
        .expect("Failed to run jqui --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("jqui"), "Help should contain 'jqui'");
    assert!(
        stdout.contains("Interactive jq query builder"),
        "Help should contain description"
    );
}

#[test]
fn test_cli_check() {
    let output = Command::new("cargo")
        .args(["run", "--", "--check"])
        .output()
        .expect("Failed to run jqui --check");

    // Should succeed if jq is installed
    assert!(
        output.status.success(),
        "Check should succeed when jq is installed"
    );
}

// Note: Full TUI tests would require a pseudo-terminal
// For now, we test the core components separately

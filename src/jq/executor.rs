use crate::error::{JquiError, Result};
use std::process::{Command, Stdio};
use tracing::debug;

/// Executor for jq commands
pub struct JqExecutor {
    jq_path: String,
}

impl JqExecutor {
    /// Create a new JqExecutor
    pub fn new() -> Result<Self> {
        let jq_path = Self::find_jq()?;
        Ok(Self { jq_path })
    }

    /// Find jq in PATH
    fn find_jq() -> Result<String> {
        #[cfg(target_os = "windows")]
        let jq_name = "jq.exe";
        #[cfg(not(target_os = "windows"))]
        let jq_name = "jq";

        // Try to find jq in PATH
        match which::which(jq_name) {
            Ok(path) => Ok(path.to_string_lossy().to_string()),
            Err(_) => Err(JquiError::JqNotFound),
        }
    }

    /// Execute a jq query on JSON input
    pub fn execute(&self, json_input: &str, query: &str) -> Result<String> {
        debug!("Executing jq query: {}", query);

        // Handle empty or identity query
        if query.is_empty() || query == "." {
            return Ok(json_input.to_string());
        }

        let mut child = Command::new(&self.jq_path)
            .arg("-r") // Raw output
            .arg(query)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| JquiError::JqExecution(format!("Failed to spawn jq: {}", e)))?;

        // Write JSON to stdin
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            stdin.write_all(json_input.as_bytes()).map_err(|e| {
                JquiError::JqExecution(format!("Failed to write to jq stdin: {}", e))
            })?;
        }

        // Wait for completion and get output
        let output = child
            .wait_with_output()
            .map_err(|e| JquiError::JqExecution(format!("Failed to wait for jq: {}", e)))?;

        if output.status.success() {
            let result = String::from_utf8_lossy(&output.stdout).to_string();
            Ok(result)
        } else {
            let error = String::from_utf8_lossy(&output.stderr).to_string();
            Err(JquiError::JqExecution(error))
        }
    }

    /// Check if jq is available and return version
    pub fn version(&self) -> Result<String> {
        let output = Command::new(&self.jq_path)
            .arg("--version")
            .output()
            .map_err(|e| JquiError::JqExecution(format!("Failed to get jq version: {}", e)))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(JquiError::JqExecution(
                "Failed to get jq version".to_string(),
            ))
        }
    }
}

/// Check if jq is installed and working
pub fn check_jq() -> Result<String> {
    let executor = JqExecutor::new()?;
    executor.version()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jq_installation() {
        assert!(check_jq().is_ok());
    }

    #[test]
    fn test_identity_query() {
        let executor = JqExecutor::new().unwrap();
        let json = r#"{"name": "test"}"#;
        let result = executor.execute(json, ".").unwrap();
        assert!(result.contains("test"));
    }

    #[test]
    fn test_simple_query() {
        let executor = JqExecutor::new().unwrap();
        let json = r#"{"name": "Alice", "age": 30}"#;
        let result = executor.execute(json, ".name").unwrap();
        assert_eq!(result.trim(), "Alice");
    }
}

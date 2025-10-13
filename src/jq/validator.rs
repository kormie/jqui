use crate::error::{JquiError, Result};

/// Validator for jq query syntax
pub struct JqValidator;

impl JqValidator {
    /// Validate a jq query syntax
    pub fn validate(query: &str) -> Result<()> {
        // Basic syntax validation
        if query.is_empty() {
            return Ok(());
        }

        // Check for balanced brackets and parentheses
        Self::check_balanced(query)?;

        // TODO: More sophisticated validation
        // - Check for valid jq functions
        // - Check for proper pipe syntax
        // - Validate filter expressions

        Ok(())
    }

    /// Check if brackets and parentheses are balanced
    fn check_balanced(query: &str) -> Result<()> {
        let mut stack = Vec::new();

        for ch in query.chars() {
            match ch {
                '(' | '[' | '{' => stack.push(ch),
                ')' => {
                    if stack.pop() != Some('(') {
                        return Err(JquiError::InvalidQuery("Unmatched parentheses".to_string()));
                    }
                }
                ']' => {
                    if stack.pop() != Some('[') {
                        return Err(JquiError::InvalidQuery("Unmatched brackets".to_string()));
                    }
                }
                '}' => {
                    if stack.pop() != Some('{') {
                        return Err(JquiError::InvalidQuery("Unmatched braces".to_string()));
                    }
                }
                _ => {}
            }
        }

        if !stack.is_empty() {
            return Err(JquiError::InvalidQuery("Unclosed brackets".to_string()));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_queries() {
        assert!(JqValidator::validate(".").is_ok());
        assert!(JqValidator::validate(".name").is_ok());
        assert!(JqValidator::validate(".items[]").is_ok());
        assert!(JqValidator::validate(".items[] | select(.active)").is_ok());
    }

    #[test]
    fn test_invalid_queries() {
        assert!(JqValidator::validate(".items[").is_err());
        assert!(JqValidator::validate(".items]").is_err());
        assert!(JqValidator::validate("select(.active").is_err());
    }
}

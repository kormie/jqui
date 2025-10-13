use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// User configuration and settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Theme to use (dark, light)
    pub theme: String,
    
    /// Number of spaces for JSON indentation
    pub json_indent: usize,
    
    /// Maximum history size
    pub history_size: usize,
    
    /// Whether to auto-format JSON
    pub auto_format: bool,
    
    /// Whether to show line numbers
    pub show_line_numbers: bool,
    
    /// Saved queries
    pub saved_queries: Vec<SavedQuery>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedQuery {
    pub name: String,
    pub query: String,
    pub description: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            json_indent: 2,
            history_size: 100,
            auto_format: true,
            show_line_numbers: false,
            saved_queries: Vec::new(),
        }
    }
}

impl Settings {
    /// Load settings from file
    pub fn load() -> anyhow::Result<Self> {
        let config_path = Self::config_path()?;
        
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let settings: Settings = toml::from_str(&content)?;
            Ok(settings)
        } else {
            Ok(Self::default())
        }
    }

    /// Save settings to file
    pub fn save(&self) -> anyhow::Result<()> {
        let config_path = Self::config_path()?;
        
        // Create config directory if it doesn't exist
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(self)?;
        std::fs::write(&config_path, content)?;
        
        Ok(())
    }

    /// Get the config file path
    fn config_path() -> anyhow::Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
        
        Ok(config_dir.join("jqui").join("config.toml"))
    }

    /// Add a saved query
    pub fn add_saved_query(&mut self, name: String, query: String, description: Option<String>) {
        self.saved_queries.push(SavedQuery {
            name,
            query,
            description,
        });
    }

    /// Remove a saved query by name
    pub fn remove_saved_query(&mut self, name: &str) {
        self.saved_queries.retain(|q| q.name != name);
    }

    /// Get a saved query by name
    pub fn get_saved_query(&self, name: &str) -> Option<&SavedQuery> {
        self.saved_queries.iter().find(|q| q.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_settings() {
        let settings = Settings::default();
        assert_eq!(settings.theme, "dark");
        assert_eq!(settings.json_indent, 2);
        assert_eq!(settings.history_size, 100);
    }

    #[test]
    fn test_add_saved_query() {
        let mut settings = Settings::default();
        settings.add_saved_query(
            "test".to_string(),
            ".name".to_string(),
            Some("Get name field".to_string()),
        );
        
        assert_eq!(settings.saved_queries.len(), 1);
        assert_eq!(settings.saved_queries[0].name, "test");
    }

    #[test]
    fn test_remove_saved_query() {
        let mut settings = Settings::default();
        settings.add_saved_query("test".to_string(), ".name".to_string(), None);
        settings.remove_saved_query("test");
        
        assert_eq!(settings.saved_queries.len(), 0);
    }
}

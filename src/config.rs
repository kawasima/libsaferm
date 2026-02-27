use serde::Deserialize;

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Allow,
    Deny,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Rule {
    pub action: Action,
    pub path: String,
    #[serde(default)]
    pub priority: i32,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub default_action: Action,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let path = std::env::var("SAFERM_CONF")
            .unwrap_or_else(|_| "/etc/saferm.toml".to_string());

        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read config {}: {}", path, e))?;

        let mut config: Config = basic_toml::from_str(&content)
            .map_err(|e| format!("Failed to parse config {}: {}", path, e))?;

        // Sort rules by priority descending (highest first) for short-circuit evaluation
        config.rules.sort_by(|a, b| b.priority.cmp(&a.priority));

        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_config() {
        let toml = r#"
default_action = "allow"

[[rules]]
action = "deny"
path = "/etc/**"
priority = 100

[[rules]]
action = "allow"
path = "/etc/resolv.conf"
priority = 200
"#;
        let mut config: Config = basic_toml::from_str(toml).unwrap();
        config.rules.sort_by(|a, b| b.priority.cmp(&a.priority));

        assert_eq!(config.default_action, Action::Allow);
        assert_eq!(config.rules.len(), 2);
        // Higher priority first
        assert_eq!(config.rules[0].priority, 200);
        assert_eq!(config.rules[0].action, Action::Allow);
        assert_eq!(config.rules[1].priority, 100);
        assert_eq!(config.rules[1].action, Action::Deny);
    }

    #[test]
    fn parse_deny_default() {
        let toml = r#"
default_action = "deny"
"#;
        let config: Config = basic_toml::from_str(toml).unwrap();
        assert_eq!(config.default_action, Action::Deny);
        assert!(config.rules.is_empty());
    }

    #[test]
    fn parse_priority_defaults_to_zero() {
        let toml = r#"
default_action = "allow"

[[rules]]
action = "deny"
path = "/etc/**"
"#;
        let config: Config = basic_toml::from_str(toml).unwrap();
        assert_eq!(config.rules[0].priority, 0);
    }

    #[test]
    fn parse_invalid_action() {
        let toml = r#"
default_action = "maybe"
"#;
        let result: Result<Config, _> = basic_toml::from_str(toml);
        assert!(result.is_err());
    }
}

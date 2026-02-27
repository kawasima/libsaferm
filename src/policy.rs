use glob_match::glob_match;

use crate::config::{Action, Config};

pub struct MatchedRule<'a> {
    pub pattern: &'a str,
    pub priority: i32,
}

pub struct PolicyDecision<'a> {
    pub action: Action,
    pub matched_rule: Option<MatchedRule<'a>>,
}

/// Evaluate whether a given absolute path is allowed to be deleted.
/// Rules are already sorted by priority descending in the Config.
pub fn evaluate<'a>(config: &'a Config, path: &str) -> PolicyDecision<'a> {
    for rule in &config.rules {
        if glob_match(&rule.path, path) {
            return PolicyDecision {
                action: rule.action,
                matched_rule: Some(MatchedRule {
                    pattern: &rule.path,
                    priority: rule.priority,
                }),
            };
        }
    }

    PolicyDecision {
        action: config.default_action,
        matched_rule: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Rule;

    fn make_config(default: Action, rules: Vec<Rule>) -> Config {
        let mut config = Config {
            default_action: default,
            rules,
        };
        config.rules.sort_by(|a, b| b.priority.cmp(&a.priority));
        config
    }

    #[test]
    fn deny_matches_glob() {
        let config = make_config(
            Action::Allow,
            vec![Rule {
                action: Action::Deny,
                path: "/etc/**".to_string(),
                priority: 100,
            }],
        );
        let decision = evaluate(&config, "/etc/passwd");
        assert_eq!(decision.action, Action::Deny);
        assert!(decision.matched_rule.is_some());
    }

    #[test]
    fn higher_priority_allow_overrides_deny() {
        let config = make_config(
            Action::Allow,
            vec![
                Rule {
                    action: Action::Deny,
                    path: "/etc/**".to_string(),
                    priority: 100,
                },
                Rule {
                    action: Action::Allow,
                    path: "/etc/resolv.conf".to_string(),
                    priority: 200,
                },
            ],
        );
        let decision = evaluate(&config, "/etc/resolv.conf");
        assert_eq!(decision.action, Action::Allow);
    }

    #[test]
    fn no_match_returns_default() {
        let config = make_config(
            Action::Deny,
            vec![Rule {
                action: Action::Allow,
                path: "/tmp/**".to_string(),
                priority: 100,
            }],
        );
        let decision = evaluate(&config, "/home/user/file.txt");
        assert_eq!(decision.action, Action::Deny);
        assert!(decision.matched_rule.is_none());
    }

    #[test]
    fn empty_rules_returns_default() {
        let config = make_config(Action::Allow, vec![]);
        let decision = evaluate(&config, "/any/path");
        assert_eq!(decision.action, Action::Allow);
        assert!(decision.matched_rule.is_none());
    }

    #[test]
    fn glob_star_pattern() {
        let config = make_config(
            Action::Allow,
            vec![Rule {
                action: Action::Deny,
                path: "/tmp/*.log".to_string(),
                priority: 100,
            }],
        );
        assert_eq!(evaluate(&config, "/tmp/app.log").action, Action::Deny);
        assert_eq!(evaluate(&config, "/tmp/app.txt").action, Action::Allow);
        assert_eq!(
            evaluate(&config, "/tmp/sub/app.log").action,
            Action::Allow
        );
    }
}

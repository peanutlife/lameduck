use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::parser::{PolicyFile, Verdict};
use crate::proxy::router::ResolvedAction;

#[derive(Debug)]
pub struct PolicyEvaluator {
    policy: PolicyFile,
    rate_counters: Mutex<HashMap<String, RateCounter>>,
}

#[derive(Debug)]
struct RateCounter {
    count: u32,
    window_start: Instant,
    max_count: u32,
    window_duration: Duration,
}

#[derive(Debug, Clone)]
pub struct PolicyDecision {
    pub verdict: Verdict,
    pub service: String,
    pub action: String,
    pub rule_matched: bool,
    pub rate_limited: bool,
    pub reason: String,
}

impl PolicyEvaluator {
    pub fn new(policy: PolicyFile) -> Self {
        Self {
            policy,
            rate_counters: Mutex::new(HashMap::new()),
        }
    }

    pub fn evaluate(&self, action: &ResolvedAction) -> PolicyDecision {
        let account = match self.policy.accounts.get(&action.service) {
            Some(a) => a,
            None => {
                return PolicyDecision {
                    verdict: Verdict::Deny,
                    service: action.service.clone(),
                    action: action.action.clone(),
                    rule_matched: false,
                    rate_limited: false,
                    reason: format!("No policy defined for service '{}'", action.service),
                };
            }
        };

        let rule = account.rules.iter().find(|r| r.action == action.action);

        match rule {
            Some(rule) => {
                if rule.verdict == Verdict::Deny {
                    return PolicyDecision {
                        verdict: Verdict::Deny,
                        service: action.service.clone(),
                        action: action.action.clone(),
                        rule_matched: true,
                        rate_limited: false,
                        reason: format!("Policy explicitly denies '{}'", action.action),
                    };
                }

                if let Some(ref limit_str) = rule.rate_limit {
                    if self.is_rate_limited(&action.service, &action.action, limit_str) {
                        return PolicyDecision {
                            verdict: Verdict::Deny,
                            service: action.service.clone(),
                            action: action.action.clone(),
                            rule_matched: true,
                            rate_limited: true,
                            reason: format!(
                                "Rate limit exceeded for '{}': {}",
                                action.action, limit_str
                            ),
                        };
                    }
                }

                PolicyDecision {
                    verdict: Verdict::Allow,
                    service: action.service.clone(),
                    action: action.action.clone(),
                    rule_matched: true,
                    rate_limited: false,
                    reason: format!("Policy allows '{}'", action.action),
                }
            }
            None => PolicyDecision {
                verdict: Verdict::Deny,
                service: action.service.clone(),
                action: action.action.clone(),
                rule_matched: false,
                rate_limited: false,
                reason: format!("No rule for '{}' — default deny", action.action),
            },
        }
    }

    pub fn reload(&mut self, policy: PolicyFile) {
        self.policy = policy;
        self.rate_counters.lock().expect("lock poisoned").clear();
    }

    pub fn policy(&self) -> &PolicyFile {
        &self.policy
    }

    fn is_rate_limited(&self, service: &str, action: &str, limit_str: &str) -> bool {
        let (max_count, window) = match parse_rate_limit(limit_str) {
            Some(v) => v,
            None => return false,
        };

        let key = format!("{}.{}", service, action);
        let mut counters = self.rate_counters.lock().expect("lock poisoned");
        let counter = counters.entry(key).or_insert(RateCounter {
            count: 0,
            window_start: Instant::now(),
            max_count,
            window_duration: window,
        });

        if counter.window_start.elapsed() >= counter.window_duration {
            counter.count = 0;
            counter.window_start = Instant::now();
        }

        counter.count += 1;
        counter.count > counter.max_count
    }
}

fn parse_rate_limit(s: &str) -> Option<(u32, Duration)> {
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() != 2 {
        return None;
    }
    let count: u32 = parts[0].parse().ok()?;
    let duration = match parts[1] {
        "second" => Duration::from_secs(1),
        "minute" => Duration::from_secs(60),
        "hour" => Duration::from_secs(3600),
        "day" => Duration::from_secs(86400),
        _ => return None,
    };
    Some((count, duration))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::parser::parse_policy_str;

    fn balanced_evaluator() -> PolicyEvaluator {
        let yaml = include_str!("../../policies/balanced.yaml");
        let policy = parse_policy_str(yaml).unwrap();
        PolicyEvaluator::new(policy)
    }

    #[test]
    fn allow_gmail_read() {
        let eval = balanced_evaluator();
        let action = ResolvedAction {
            service: "gmail".to_string(),
            action: "messages.list".to_string(),
        };
        let decision = eval.evaluate(&action);
        assert_eq!(decision.verdict, Verdict::Allow);
        assert!(decision.rule_matched);
        assert!(!decision.rate_limited);
    }

    #[test]
    fn deny_gmail_delete() {
        let eval = balanced_evaluator();
        let action = ResolvedAction {
            service: "gmail".to_string(),
            action: "messages.delete".to_string(),
        };
        let decision = eval.evaluate(&action);
        assert_eq!(decision.verdict, Verdict::Deny);
        assert!(decision.rule_matched);
    }

    #[test]
    fn deny_gmail_batch_delete() {
        let eval = balanced_evaluator();
        let action = ResolvedAction {
            service: "gmail".to_string(),
            action: "messages.batchDelete".to_string(),
        };
        let decision = eval.evaluate(&action);
        assert_eq!(decision.verdict, Verdict::Deny);
    }

    #[test]
    fn deny_gmail_trash() {
        let eval = balanced_evaluator();
        let action = ResolvedAction {
            service: "gmail".to_string(),
            action: "messages.trash".to_string(),
        };
        let decision = eval.evaluate(&action);
        assert_eq!(decision.verdict, Verdict::Deny);
    }

    #[test]
    fn default_deny_unknown_action() {
        let eval = balanced_evaluator();
        let action = ResolvedAction {
            service: "gmail".to_string(),
            action: "messages.purge".to_string(),
        };
        let decision = eval.evaluate(&action);
        assert_eq!(decision.verdict, Verdict::Deny);
        assert!(!decision.rule_matched);
    }

    #[test]
    fn default_deny_unknown_service() {
        let eval = balanced_evaluator();
        let action = ResolvedAction {
            service: "dropbox".to_string(),
            action: "files.list".to_string(),
        };
        let decision = eval.evaluate(&action);
        assert_eq!(decision.verdict, Verdict::Deny);
    }

    #[test]
    fn allow_drive_read() {
        let eval = balanced_evaluator();
        let action = ResolvedAction {
            service: "drive".to_string(),
            action: "files.list".to_string(),
        };
        let decision = eval.evaluate(&action);
        assert_eq!(decision.verdict, Verdict::Allow);
    }

    #[test]
    fn deny_drive_delete() {
        let eval = balanced_evaluator();
        let action = ResolvedAction {
            service: "drive".to_string(),
            action: "files.delete".to_string(),
        };
        let decision = eval.evaluate(&action);
        assert_eq!(decision.verdict, Verdict::Deny);
    }

    #[test]
    fn rate_limit_enforcement() {
        let eval = balanced_evaluator();
        let action = ResolvedAction {
            service: "gmail".to_string(),
            action: "messages.send".to_string(),
        };

        // The balanced policy allows 20/hour for messages.send
        for i in 0..20 {
            let decision = eval.evaluate(&action);
            assert_eq!(
                decision.verdict,
                Verdict::Allow,
                "Should allow request #{} (within limit)",
                i + 1
            );
        }

        let decision = eval.evaluate(&action);
        assert_eq!(decision.verdict, Verdict::Deny);
        assert!(decision.rate_limited);
    }

    #[test]
    fn parse_rate_limit_valid() {
        assert_eq!(
            parse_rate_limit("20/hour"),
            Some((20, Duration::from_secs(3600)))
        );
        assert_eq!(
            parse_rate_limit("5/minute"),
            Some((5, Duration::from_secs(60)))
        );
        assert_eq!(
            parse_rate_limit("100/day"),
            Some((100, Duration::from_secs(86400)))
        );
    }

    #[test]
    fn parse_rate_limit_invalid() {
        assert_eq!(parse_rate_limit("invalid"), None);
        assert_eq!(parse_rate_limit("20/century"), None);
        assert_eq!(parse_rate_limit("abc/hour"), None);
    }
}

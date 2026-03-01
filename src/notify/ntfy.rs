use reqwest::Client;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum NotifyError {
    #[error("Notification failed: {0}")]
    SendFailed(#[from] reqwest::Error),
}

pub struct NtfyNotifier {
    client: Client,
    topic: String,
    enabled: bool,
}

impl NtfyNotifier {
    pub fn new(topic: &str) -> Self {
        Self {
            client: Client::new(),
            topic: topic.to_string(),
            enabled: true,
        }
    }

    pub fn disabled() -> Self {
        Self {
            client: Client::new(),
            topic: String::new(),
            enabled: false,
        }
    }

    pub async fn notify_deny(
        &self,
        agent_id: &str,
        service: &str,
        action: &str,
        reason: &str,
    ) -> Result<(), NotifyError> {
        if !self.enabled || self.topic.is_empty() {
            return Ok(());
        }

        let title = format!("lameduck: {} blocked", action);
        let message = format!(
            "Agent '{}' attempted {}.{}\nReason: {}",
            agent_id, service, action, reason
        );

        self.send(&title, &message, 4).await
    }

    pub async fn notify_rate_limit(
        &self,
        agent_id: &str,
        service: &str,
        action: &str,
    ) -> Result<(), NotifyError> {
        if !self.enabled || self.topic.is_empty() {
            return Ok(());
        }

        let title = "lameduck: rate limit exceeded".to_string();
        let message = format!(
            "Agent '{}' exceeded rate limit for {}.{}",
            agent_id, service, action
        );

        self.send(&title, &message, 3).await
    }

    pub async fn notify_unknown_agent(&self, details: &str) -> Result<(), NotifyError> {
        if !self.enabled || self.topic.is_empty() {
            return Ok(());
        }

        self.send("lameduck: unknown agent", details, 5).await
    }

    async fn send(&self, title: &str, message: &str, priority: u8) -> Result<(), NotifyError> {
        self.client
            .post(format!("https://ntfy.sh/{}", self.topic))
            .header("Title", title)
            .header("Priority", priority.to_string())
            .header("Tags", "shield")
            .body(message.to_string())
            .send()
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_notifier_does_nothing() {
        let notifier = NtfyNotifier::disabled();
        assert!(!notifier.enabled);
    }

    #[test]
    fn new_notifier_is_enabled() {
        let notifier = NtfyNotifier::new("test-topic");
        assert!(notifier.enabled);
        assert_eq!(notifier.topic, "test-topic");
    }
}

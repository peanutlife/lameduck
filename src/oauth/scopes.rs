use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum ScopeRisk {
    Safe,
    Dangerous,
}

#[derive(Debug, Clone)]
pub struct ScopeDefinition {
    pub name: String,
    pub url: String,
    pub risk: ScopeRisk,
    pub description: String,
}

pub fn google_scopes() -> HashMap<String, ScopeDefinition> {
    let mut scopes = HashMap::new();

    // Gmail
    scopes.insert(
        "gmail.readonly".into(),
        ScopeDefinition {
            name: "gmail.readonly".into(),
            url: "https://www.googleapis.com/auth/gmail.readonly".into(),
            risk: ScopeRisk::Safe,
            description: "Read all email messages and metadata".into(),
        },
    );
    scopes.insert(
        "gmail.send".into(),
        ScopeDefinition {
            name: "gmail.send".into(),
            url: "https://www.googleapis.com/auth/gmail.send".into(),
            risk: ScopeRisk::Safe,
            description: "Send email on your behalf".into(),
        },
    );
    scopes.insert(
        "gmail.labels".into(),
        ScopeDefinition {
            name: "gmail.labels".into(),
            url: "https://www.googleapis.com/auth/gmail.labels".into(),
            risk: ScopeRisk::Safe,
            description: "Manage mailbox labels".into(),
        },
    );
    scopes.insert(
        "gmail.modify".into(),
        ScopeDefinition {
            name: "gmail.modify".into(),
            url: "https://www.googleapis.com/auth/gmail.modify".into(),
            risk: ScopeRisk::Dangerous,
            description: "Read, send, delete, and manage email".into(),
        },
    );
    scopes.insert(
        "gmail.delete".into(),
        ScopeDefinition {
            name: "gmail.delete".into(),
            url: "https://mail.google.com/".into(),
            risk: ScopeRisk::Dangerous,
            description: "Full access including permanent delete".into(),
        },
    );
    scopes.insert(
        "gmail.settings".into(),
        ScopeDefinition {
            name: "gmail.settings".into(),
            url: "https://www.googleapis.com/auth/gmail.settings.basic".into(),
            risk: ScopeRisk::Dangerous,
            description: "Manage Gmail settings".into(),
        },
    );

    // Drive
    scopes.insert(
        "drive.readonly".into(),
        ScopeDefinition {
            name: "drive.readonly".into(),
            url: "https://www.googleapis.com/auth/drive.readonly".into(),
            risk: ScopeRisk::Safe,
            description: "See and download all your Google Drive files".into(),
        },
    );
    scopes.insert(
        "drive.metadata".into(),
        ScopeDefinition {
            name: "drive.metadata".into(),
            url: "https://www.googleapis.com/auth/drive.metadata.readonly".into(),
            risk: ScopeRisk::Safe,
            description: "View metadata for files in your Drive".into(),
        },
    );
    scopes.insert(
        "drive.file".into(),
        ScopeDefinition {
            name: "drive.file".into(),
            url: "https://www.googleapis.com/auth/drive.file".into(),
            risk: ScopeRisk::Dangerous,
            description: "Create, edit, and delete files in Drive".into(),
        },
    );
    scopes.insert(
        "drive.appdata".into(),
        ScopeDefinition {
            name: "drive.appdata".into(),
            url: "https://www.googleapis.com/auth/drive.appdata".into(),
            risk: ScopeRisk::Dangerous,
            description: "Access app-specific data in Drive".into(),
        },
    );

    // Calendar
    scopes.insert(
        "calendar.readonly".into(),
        ScopeDefinition {
            name: "calendar.readonly".into(),
            url: "https://www.googleapis.com/auth/calendar.readonly".into(),
            risk: ScopeRisk::Safe,
            description: "View your calendars and events".into(),
        },
    );
    scopes.insert(
        "calendar.events".into(),
        ScopeDefinition {
            name: "calendar.events".into(),
            url: "https://www.googleapis.com/auth/calendar.events".into(),
            risk: ScopeRisk::Dangerous,
            description: "Create, edit, and delete calendar events".into(),
        },
    );

    scopes
}

pub fn slack_scopes() -> HashMap<String, ScopeDefinition> {
    let mut scopes = HashMap::new();

    scopes.insert(
        "channels:read".into(),
        ScopeDefinition {
            name: "channels:read".into(),
            url: "channels:read".into(),
            risk: ScopeRisk::Safe,
            description: "View basic channel information".into(),
        },
    );
    scopes.insert(
        "users:read".into(),
        ScopeDefinition {
            name: "users:read".into(),
            url: "users:read".into(),
            risk: ScopeRisk::Safe,
            description: "View basic user information".into(),
        },
    );
    scopes.insert(
        "chat:write".into(),
        ScopeDefinition {
            name: "chat:write".into(),
            url: "chat:write".into(),
            risk: ScopeRisk::Dangerous,
            description: "Send messages as the app".into(),
        },
    );
    scopes.insert(
        "files:write".into(),
        ScopeDefinition {
            name: "files:write".into(),
            url: "files:write".into(),
            risk: ScopeRisk::Dangerous,
            description: "Upload, edit, and delete files".into(),
        },
    );

    scopes
}

pub fn github_scopes() -> HashMap<String, ScopeDefinition> {
    let mut scopes = HashMap::new();

    scopes.insert(
        "repo:read".into(),
        ScopeDefinition {
            name: "repo:read".into(),
            url: "repo:read".into(),
            risk: ScopeRisk::Safe,
            description: "Read access to repositories".into(),
        },
    );
    scopes.insert(
        "issues:read".into(),
        ScopeDefinition {
            name: "issues:read".into(),
            url: "issues:read".into(),
            risk: ScopeRisk::Safe,
            description: "Read access to issues".into(),
        },
    );
    scopes.insert(
        "repo:write".into(),
        ScopeDefinition {
            name: "repo:write".into(),
            url: "repo".into(),
            risk: ScopeRisk::Dangerous,
            description: "Full access to repositories".into(),
        },
    );

    scopes
}

/// Resolve user-friendly scope names to actual OAuth scope URLs.
pub fn resolve_google_scope_urls(names: &[String]) -> Vec<String> {
    let all = google_scopes();
    names
        .iter()
        .filter_map(|n| all.get(n).map(|s| s.url.clone()))
        .collect()
}

/// Check if any requested scopes are dangerous.
pub fn check_dangerous_scopes(names: &[String]) -> Vec<String> {
    let all = google_scopes();
    names
        .iter()
        .filter(|n| {
            all.get(n.as_str())
                .map(|s| s.risk == ScopeRisk::Dangerous)
                .unwrap_or(false)
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_safe_scopes() {
        let names = vec!["gmail.readonly".to_string(), "gmail.send".to_string()];
        let urls = resolve_google_scope_urls(&names);
        assert_eq!(urls.len(), 2);
        assert!(urls[0].contains("gmail.readonly"));
        assert!(urls[1].contains("gmail.send"));
    }

    #[test]
    fn detect_dangerous_scopes() {
        let names = vec![
            "gmail.readonly".to_string(),
            "gmail.modify".to_string(),
            "gmail.delete".to_string(),
        ];
        let dangerous = check_dangerous_scopes(&names);
        assert_eq!(dangerous.len(), 2);
        assert!(dangerous.contains(&"gmail.modify".to_string()));
        assert!(dangerous.contains(&"gmail.delete".to_string()));
    }

    #[test]
    fn no_dangerous_in_safe_set() {
        let names = vec!["gmail.readonly".to_string(), "gmail.send".to_string()];
        let dangerous = check_dangerous_scopes(&names);
        assert!(dangerous.is_empty());
    }
}

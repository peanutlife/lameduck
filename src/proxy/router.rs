use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedAction {
    pub service: String,
    pub action: String,
}

#[derive(Error, Debug)]
pub enum RouteError {
    #[error("Unknown API path: {method} {path}")]
    UnknownRoute { method: String, path: String },
}

pub fn resolve_action(method: &str, path: &str) -> Result<ResolvedAction, RouteError> {
    if let Some(action) = resolve_gmail(method, path) {
        return Ok(action);
    }
    if let Some(action) = resolve_drive(method, path) {
        return Ok(action);
    }
    if let Some(action) = resolve_calendar(method, path) {
        return Ok(action);
    }
    if let Some(action) = resolve_slack(method, path) {
        return Ok(action);
    }
    if let Some(action) = resolve_github(method, path) {
        return Ok(action);
    }

    Err(RouteError::UnknownRoute {
        method: method.to_string(),
        path: path.to_string(),
    })
}

fn resolve_gmail(method: &str, path: &str) -> Option<ResolvedAction> {
    let rest = path.strip_prefix("/gmail/v1/users/me/")?;
    let segments: Vec<&str> = rest.split('/').collect();

    let action = match (method, segments.as_slice()) {
        ("GET", ["messages"]) => "messages.list",
        ("GET", ["messages", _id]) => "messages.get",
        ("POST", ["messages", "send"]) => "messages.send",
        ("DELETE", ["messages", _id]) => "messages.delete",
        ("POST", ["messages", "batchDelete"]) => "messages.batchDelete",
        ("POST", ["messages", _id, "trash"]) => "messages.trash",
        ("POST", ["messages", _id, "untrash"]) => "messages.untrash",
        ("POST", ["messages", _id, "modify"]) => "messages.modify",
        ("GET", ["labels"]) => "labels.list",
        ("GET", ["labels", _id]) => "labels.get",
        ("POST", ["labels"]) => "labels.create",
        ("PUT", ["labels", _id]) => "labels.update",
        ("DELETE", ["labels", _id]) => "labels.delete",
        ("GET", ["drafts"]) => "drafts.list",
        ("GET", ["drafts", _id]) => "drafts.get",
        ("POST", ["drafts"]) => "drafts.create",
        ("POST", ["drafts", "send"]) => "drafts.send",
        ("GET", ["threads"]) => "threads.list",
        ("GET", ["threads", _id]) => "threads.get",
        _ => return None,
    };

    Some(ResolvedAction {
        service: "gmail".to_string(),
        action: action.to_string(),
    })
}

fn resolve_drive(method: &str, path: &str) -> Option<ResolvedAction> {
    let rest = path.strip_prefix("/drive/v3/")?;
    let segments: Vec<&str> = rest.split('/').collect();

    let action = match (method, segments.as_slice()) {
        ("GET", ["files"]) => "files.list",
        ("GET", ["files", _id]) => "files.get",
        ("POST", ["files"]) => "files.create",
        ("PATCH", ["files", _id]) | ("PUT", ["files", _id]) => "files.update",
        ("DELETE", ["files", _id]) => "files.delete",
        ("GET", ["files", _id, "export"]) => "files.export",
        ("GET", ["files", _id, "comments"]) => "comments.list",
        ("GET", ["files", _id, "permissions"]) => "permissions.list",
        _ => return None,
    };

    Some(ResolvedAction {
        service: "drive".to_string(),
        action: action.to_string(),
    })
}

fn resolve_calendar(method: &str, path: &str) -> Option<ResolvedAction> {
    let rest = path.strip_prefix("/calendar/v3/")?;
    let segments: Vec<&str> = rest.split('/').collect();

    let action = match (method, segments.as_slice()) {
        ("GET", ["calendars", _id, "events"]) => "events.list",
        ("GET", ["calendars", _id, "events", _eid]) => "events.get",
        ("POST", ["calendars", _id, "events"]) => "events.insert",
        ("PUT", ["calendars", _id, "events", _eid])
        | ("PATCH", ["calendars", _id, "events", _eid]) => "events.update",
        ("DELETE", ["calendars", _id, "events", _eid]) => "events.delete",
        ("GET", ["users", "me", "calendarList"]) => "calendarList.list",
        _ => return None,
    };

    Some(ResolvedAction {
        service: "calendar".to_string(),
        action: action.to_string(),
    })
}

fn resolve_slack(method: &str, path: &str) -> Option<ResolvedAction> {
    let rest = path.strip_prefix("/api/")?;

    let action = match (method, rest) {
        ("GET" | "POST", "conversations.list") => "conversations.list",
        ("GET" | "POST", "conversations.history") => "conversations.history",
        ("GET" | "POST", "conversations.info") => "conversations.info",
        ("POST", "chat.postMessage") => "chat.postMessage",
        ("POST", "chat.update") => "chat.update",
        ("POST", "chat.delete") => "chat.delete",
        ("GET" | "POST", "users.list") => "users.list",
        ("GET" | "POST", "users.info") => "users.info",
        ("POST", "files.upload") => "files.upload",
        ("POST", "files.delete") => "files.delete",
        ("GET" | "POST", "channels.list") => "channels.list",
        _ => return None,
    };

    Some(ResolvedAction {
        service: "slack".to_string(),
        action: action.to_string(),
    })
}

fn resolve_github(method: &str, path: &str) -> Option<ResolvedAction> {
    let rest = path.strip_prefix("/repos/")?;
    let segments: Vec<&str> = rest.split('/').collect();

    let action = match (method, segments.as_slice()) {
        // Repos
        ("GET", [_owner, _repo]) => "repos.get",
        // Issues
        ("GET", [_owner, _repo, "issues"]) => "issues.list",
        ("GET", [_owner, _repo, "issues", _num]) => "issues.get",
        ("POST", [_owner, _repo, "issues"]) => "issues.create",
        ("PATCH", [_owner, _repo, "issues", _num]) => "issues.update",
        // Pull requests
        ("GET", [_owner, _repo, "pulls"]) => "pulls.list",
        ("GET", [_owner, _repo, "pulls", _num]) => "pulls.get",
        ("POST", [_owner, _repo, "pulls"]) => "pulls.create",
        // Contents
        ("GET", [_owner, _repo, "contents", ..]) => "contents.get",
        ("PUT", [_owner, _repo, "contents", ..]) => "contents.update",
        ("DELETE", [_owner, _repo, "contents", ..]) => "contents.delete",
        // Commits
        ("GET", [_owner, _repo, "commits"]) => "commits.list",
        ("GET", [_owner, _repo, "commits", _sha]) => "commits.get",
        // Branches
        ("GET", [_owner, _repo, "branches"]) => "branches.list",
        ("DELETE", [_owner, _repo]) => "repos.delete",
        _ => return None,
    };

    Some(ResolvedAction {
        service: "github".to_string(),
        action: action.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Gmail
    #[test]
    fn gmail_messages_list() {
        let action = resolve_action("GET", "/gmail/v1/users/me/messages").unwrap();
        assert_eq!(action.service, "gmail");
        assert_eq!(action.action, "messages.list");
    }

    #[test]
    fn gmail_messages_get() {
        let action = resolve_action("GET", "/gmail/v1/users/me/messages/abc123").unwrap();
        assert_eq!(action.service, "gmail");
        assert_eq!(action.action, "messages.get");
    }

    #[test]
    fn gmail_messages_send() {
        let action = resolve_action("POST", "/gmail/v1/users/me/messages/send").unwrap();
        assert_eq!(action.service, "gmail");
        assert_eq!(action.action, "messages.send");
    }

    #[test]
    fn gmail_messages_delete() {
        let action = resolve_action("DELETE", "/gmail/v1/users/me/messages/abc123").unwrap();
        assert_eq!(action.service, "gmail");
        assert_eq!(action.action, "messages.delete");
    }

    #[test]
    fn gmail_messages_batch_delete() {
        let action = resolve_action("POST", "/gmail/v1/users/me/messages/batchDelete").unwrap();
        assert_eq!(action.service, "gmail");
        assert_eq!(action.action, "messages.batchDelete");
    }

    #[test]
    fn gmail_messages_trash() {
        let action = resolve_action("POST", "/gmail/v1/users/me/messages/abc123/trash").unwrap();
        assert_eq!(action.service, "gmail");
        assert_eq!(action.action, "messages.trash");
    }

    #[test]
    fn gmail_messages_modify() {
        let action = resolve_action("POST", "/gmail/v1/users/me/messages/abc123/modify").unwrap();
        assert_eq!(action.service, "gmail");
        assert_eq!(action.action, "messages.modify");
    }

    // Drive
    #[test]
    fn drive_files_list() {
        let action = resolve_action("GET", "/drive/v3/files").unwrap();
        assert_eq!(action.service, "drive");
        assert_eq!(action.action, "files.list");
    }

    #[test]
    fn drive_files_get() {
        let action = resolve_action("GET", "/drive/v3/files/abc123").unwrap();
        assert_eq!(action.service, "drive");
        assert_eq!(action.action, "files.get");
    }

    #[test]
    fn drive_files_delete() {
        let action = resolve_action("DELETE", "/drive/v3/files/abc123").unwrap();
        assert_eq!(action.service, "drive");
        assert_eq!(action.action, "files.delete");
    }

    // Calendar
    #[test]
    fn calendar_events_list() {
        let action = resolve_action("GET", "/calendar/v3/calendars/primary/events").unwrap();
        assert_eq!(action.service, "calendar");
        assert_eq!(action.action, "events.list");
    }

    #[test]
    fn calendar_events_delete() {
        let action =
            resolve_action("DELETE", "/calendar/v3/calendars/primary/events/ev123").unwrap();
        assert_eq!(action.service, "calendar");
        assert_eq!(action.action, "events.delete");
    }

    // Slack
    #[test]
    fn slack_conversations_list() {
        let action = resolve_action("GET", "/api/conversations.list").unwrap();
        assert_eq!(action.service, "slack");
        assert_eq!(action.action, "conversations.list");
    }

    #[test]
    fn slack_chat_post_message() {
        let action = resolve_action("POST", "/api/chat.postMessage").unwrap();
        assert_eq!(action.service, "slack");
        assert_eq!(action.action, "chat.postMessage");
    }

    // GitHub
    #[test]
    fn github_issues_list() {
        let action = resolve_action("GET", "/repos/owner/repo/issues").unwrap();
        assert_eq!(action.service, "github");
        assert_eq!(action.action, "issues.list");
    }

    #[test]
    fn github_repo_delete() {
        let action = resolve_action("DELETE", "/repos/owner/repo").unwrap();
        assert_eq!(action.service, "github");
        assert_eq!(action.action, "repos.delete");
    }

    // Unknown
    #[test]
    fn unknown_route_error() {
        let result = resolve_action("GET", "/unknown/v1/something");
        assert!(result.is_err());
    }
}

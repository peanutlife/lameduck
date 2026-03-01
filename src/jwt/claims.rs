use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProxyClaims {
    pub sub: String,
    pub iss: String,
    pub aud: String,
    pub iat: i64,
    pub exp: i64,
    pub agent_name: String,
    pub services: Vec<String>,
}

impl ProxyClaims {
    pub fn new(agent_id: &str, agent_name: &str, services: Vec<String>, ttl_hours: i64) -> Self {
        let now = Utc::now();
        Self {
            sub: agent_id.to_string(),
            iss: "lameduck".to_string(),
            aud: "http://localhost:9147".to_string(),
            iat: now.timestamp(),
            exp: (now + Duration::hours(ttl_hours)).timestamp(),
            agent_name: agent_name.to_string(),
            services,
        }
    }
}

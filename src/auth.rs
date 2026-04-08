use std::collections::HashMap;

pub struct AuthService {
    users: HashMap<String, String>,
    sessions: HashMap<String, String>,
    secret: String,
}

impl AuthService {
    pub fn new(secret: &str) -> Self {
        Self {
            users: HashMap::new(),
            sessions: HashMap::new(),
            secret: secret.to_string(),
        }
    }

    pub fn register(&mut self, username: &str, password: &str) -> bool {
        if self.users.contains_key(username) {
            return false;
        }
        let hashed = self.hash_password(password);
        self.users.insert(username.to_string(), hashed);
        true
    }

    pub fn login(&mut self, username: &str, password: &str) -> Option<String> {
        let hashed = self.hash_password(password);
        match self.users.get(username) {
            Some(stored) if *stored == hashed => {
                let token = self.generate_token(username);
                self.sessions.insert(token.clone(), username.to_string());
                Some(token)
            }
            _ => None,
        }
    }

    pub fn verify_token(&self, token: &str) -> Option<&str> {
        self.sessions.get(token).map(|s| s.as_str())
    }

    pub fn logout(&mut self, token: &str) -> bool {
        self.sessions.remove(token).is_some()
    }

    pub fn user_count(&self) -> usize {
        self.users.len()
    }

    fn hash_password(&self, password: &str) -> String {
        // Simple hash for demo purposes
        let mut hash: u64 = 5381;
        for byte in password.bytes() {
            hash = hash.wrapping_mul(33).wrapping_add(byte as u64);
        }
        for byte in self.secret.bytes() {
            hash = hash.wrapping_mul(33).wrapping_add(byte as u64);
        }
        format!("{:016x}", hash)
    }

    fn generate_token(&self, username: &str) -> String {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis();
        format!("{}_{}", username, timestamp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_and_login() {
        let mut auth = AuthService::new("test_secret");
        assert!(auth.register("user1", "pass1"));
        assert!(!auth.register("user1", "pass2")); // duplicate

        let token = auth.login("user1", "pass1");
        assert!(token.is_some());

        let bad_login = auth.login("user1", "wrong");
        assert!(bad_login.is_none());
    }

    #[test]
    fn test_verify_and_logout() {
        let mut auth = AuthService::new("secret");
        auth.register("user1", "pass1");
        let token = auth.login("user1", "pass1").unwrap();

        assert_eq!(auth.verify_token(&token), Some("user1"));
        assert!(auth.logout(&token));
        assert_eq!(auth.verify_token(&token), None);
    }
}

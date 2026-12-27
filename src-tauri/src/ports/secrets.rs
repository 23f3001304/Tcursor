// A secret such as a key. It cannot be printed by accident: not in a log, an error or a test.
#[derive(Clone, PartialEq)]
pub struct Secret(String);

impl Secret {
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        (!text.is_empty()).then(|| Self(text.to_string()))
    }

    // INVARIANT: only for the one place that hands it to the service it belongs to, and for the
    // store that keeps it.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(hidden)")
    }
}

// Where secrets are kept: by the system, for this user, never in a file of ours.
pub trait SecretPort: Send + Sync {
    fn get(&self, name: &str) -> Option<Secret>;
    fn put(&self, name: &str, secret: &Secret) -> Result<(), String>;
    fn forget(&self, name: &str) -> Result<(), String>;
}

#[cfg(test)]
pub(crate) mod fake {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    pub struct FakeSecrets(Mutex<HashMap<String, Secret>>);

    impl SecretPort for FakeSecrets {
        fn get(&self, name: &str) -> Option<Secret> {
            self.0.lock().unwrap().get(name).cloned()
        }
        fn put(&self, name: &str, secret: &Secret) -> Result<(), String> {
            self.0.lock().unwrap().insert(name.into(), secret.clone());
            Ok(())
        }
        fn forget(&self, name: &str) -> Result<(), String> {
            self.0.lock().unwrap().remove(name);
            Ok(())
        }
    }

    #[test]
    fn a_secret_is_never_printed() {
        let s = Secret::new("  sk-very-private \n").unwrap();
        assert_eq!(format!("{s:?}"), "Secret(hidden)");
        assert_eq!(s.reveal(), "sk-very-private");
        assert_eq!(Secret::new("  \n"), None);
    }
}

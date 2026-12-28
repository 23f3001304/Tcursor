use super::scene::Mesh;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

// The last results of something slow, for those who ask for the same again.
pub struct Last<K, V> {
    all: Mutex<VecDeque<(K, V)>>,
    most: usize,
}

impl<K: PartialEq, V: Clone> Last<K, V> {
    pub const fn new(most: usize) -> Last<K, V> {
        Last {
            all: Mutex::new(VecDeque::new()),
            most,
        }
    }

    pub fn of(&self, key: K, make: impl FnOnce(&K) -> V) -> V {
        let all = || self.all.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut all = all();
            if let Some(i) = all.iter().position(|(k, _)| *k == key) {
                all.swap(0, i);
                return all[0].1.clone();
            }
        }
        let made = make(&key);
        let mut all = all();
        all.push_front((key, made.clone()));
        all.truncate(self.most);
        made
    }
}

// A body that is only the same as itself. INVARIANT: it is held here, so that no other one gets its address.
#[derive(Clone)]
pub struct Same(pub Arc<Mesh>);

impl PartialEq for Same {
    fn eq(&self, o: &Same) -> bool {
        Arc::ptr_eq(&self.0, &o.0)
    }
}

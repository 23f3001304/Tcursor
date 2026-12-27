use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

// How many lists of one kind are kept.
const MOST: usize = 400;

type Shelf = HashMap<TypeId, Vec<Box<dyn Any + Send>>>;

fn shelf() -> &'static Mutex<Shelf> {
    static SHELF: OnceLock<Mutex<Shelf>> = OnceLock::new();
    SHELF.get_or_init(Default::default)
}

// A list of `n` times `v`. Asking the system for memory again in every frame takes longer than the
// drawing, so lists that were given back are used again, those of the same size first.
pub fn spare<T: Copy + Send + 'static>(n: usize, v: T) -> Vec<T> {
    let mut found = {
        let mut s = shelf().lock().unwrap_or_else(|e| e.into_inner());
        let all = s.entry(TypeId::of::<Vec<T>>()).or_default();
        let room = |b: &Box<dyn Any + Send>| b.downcast_ref::<Vec<T>>().map_or(0, Vec::capacity);
        let fits = match n {
            0 => (0..all.len()).max_by_key(|i| room(&all[*i])),
            _ => (0..all.len())
                .filter(|i| room(&all[*i]) >= n)
                .min_by_key(|i| room(&all[*i])),
        };
        fits.map(|i| all.swap_remove(i))
            .and_then(|b| b.downcast::<Vec<T>>().ok())
    };
    let mut list = found.take().map_or_else(Vec::new, |b| *b);
    list.clear();
    list.resize(n, v);
    list
}

pub fn give<T: Copy + Send + 'static>(list: Vec<T>) {
    let mut s = shelf().lock().unwrap_or_else(|e| e.into_inner());
    let all = s.entry(TypeId::of::<Vec<T>>()).or_default();
    if all.len() < MOST {
        all.push(Box::new(list));
    }
}

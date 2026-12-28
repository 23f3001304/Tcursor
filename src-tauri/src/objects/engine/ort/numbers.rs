use std::ffi::c_int;

// The kinds of numbers a model takes or gives, with the numbers of the header.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Of {
    Float = 1,
    Int = 6,
    Long = 7,
    Bool = 9,
}

impl Of {
    pub fn read(n: c_int) -> Option<Of> {
        let all = [Of::Float, Of::Int, Of::Long, Of::Bool];
        all.into_iter().find(|o| *o as c_int == n)
    }

    // The bytes of the numbers as this kind.
    pub fn bytes(self, all: &[f32]) -> Vec<u8> {
        match self {
            Of::Float => all.iter().flat_map(|v| v.to_ne_bytes()).collect(),
            Of::Int => all.iter().flat_map(|v| (*v as i32).to_ne_bytes()).collect(),
            Of::Long => all.iter().flat_map(|v| (*v as i64).to_ne_bytes()).collect(),
            Of::Bool => all.iter().map(|v| (*v != 0.0) as u8).collect(),
        }
    }

    // INVARIANT: `n` numbers of this kind lie at `at`.
    pub unsafe fn numbers(self, at: *const u8, n: usize) -> Vec<f32> {
        fn all<T: Copy>(at: *const u8, n: usize, f: impl Fn(T) -> f32) -> Vec<f32> {
            let one = |i| f(unsafe { at.cast::<T>().add(i).read_unaligned() });
            (0..n).map(one).collect()
        }
        match self {
            Of::Float => all(at, n, |v: f32| v),
            Of::Int => all(at, n, |v: i32| v as f32),
            Of::Long => all(at, n, |v: i64| v as f32),
            Of::Bool => all(at, n, |v: u8| v as f32),
        }
    }
}

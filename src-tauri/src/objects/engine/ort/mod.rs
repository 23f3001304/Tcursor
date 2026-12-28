// Runs ONNX models with ONNX Runtime. That is a library which is fetched on demand, not a part of TCursor.
mod library;
mod more;
mod numbers;
mod table;

use library::{name, Own};
use numbers::Of as Kind;
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::path::Path as File;
use std::ptr::null_mut;
use std::rc::Rc;
use table::*;

pub use library::Runtime;
pub use more::{more, Node};

#[derive(Clone, Debug, PartialEq)]
pub struct Tensor {
    pub shape: Vec<i64>,
    pub data: Vec<f32>,
}

// How many threads work on it when there is no card. All of them are slower than some: a core that is slow or has
// something else to do keeps the others waiting after every step.
fn threads() -> i32 {
    const MOST: usize = 8;
    let all = std::thread::available_parallelism().map_or(2, usize::from);
    (all / 2).clamp(1, MOST) as i32
}

// One file, ready to run.
pub struct Model {
    session: Any,
    // What it takes: which kind of numbers, and in how many directions.
    takes: HashMap<String, (Kind, usize)>,
    of: Rc<Runtime>,
}

impl Model {
    // `more` is what `more()` has written, or nothing.
    pub fn open(of: &Rc<Runtime>, file: &File, more: &[u8]) -> Result<Model, String> {
        let api = &of.api;
        let mut bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        bytes.extend_from_slice(more);
        unsafe {
            let how = api.own(RELEASE_OPTIONS, |to| api.get::<Create>(CREATE_OPTIONS)(to))?;
            if of.on_card() {
                let add = api.get::<AddDevices>(ADD_DEVICES);
                let options = of.options();
                let nth = |n: usize| options.iter().map(|o| o[n].as_ptr()).collect::<Vec<Name>>();
                let (keys, values) = (nth(0), nth(1));
                api.ok(add(
                    how.it,
                    of.env,
                    of.cards.as_ptr(),
                    of.cards.len(),
                    keys.as_ptr(),
                    values.as_ptr(),
                    options.len(),
                ))?;
            } else {
                api.ok(api.get::<Threads>(THREADS)(how.it, threads()))?;
                // Otherwise it keeps all it ever took between two pictures: 6 GB instead of 1, and is no faster.
                api.ok(api.get::<Set>(KEEP_NO_MEMORY)(how.it))?;
            }
            let create = api.get::<CreateSession>(CREATE_SESSION);
            let from = bytes.as_ptr().cast();
            let session = api.made(|to| create(of.env, from, bytes.len(), how.it, to))?;
            let mut m = Model {
                session,
                takes: HashMap::new(),
                of: of.clone(),
            };
            m.takes = m.inputs()?;
            Ok(m)
        }
    }

    unsafe fn inputs(&self) -> Result<HashMap<String, (Kind, usize)>, String> {
        let api = &self.of.api;
        let mut many = 0;
        api.ok(api.get::<Count>(INPUT_COUNT)(self.session, &mut many))?;
        let place = api.made(|to| api.get::<Create>(ALLOCATOR)(to))?;
        let one = |i: usize| {
            let own = api.made(|to| api.get::<NthName>(INPUT_NAME)(self.session, i, place, to))?;
            let text = CStr::from_ptr(own.cast()).to_string_lossy().into_owned();
            api.ok(api.get::<Free>(FREE)(place, own))?;
            let kind = api.get::<NthOf>(INPUT_TYPE);
            let kind = api.own(RELEASE_TYPE, |to| kind(self.session, i, to))?;
            let tensor = api.made(|to| api.get::<Of>(TENSOR_OF_TYPE)(kind.it, to))?;
            let mut ways = 0;
            api.ok(api.get::<Count>(WAYS)(tensor, &mut ways))?;
            Ok((text, (api.kind(tensor)?, ways)))
        };
        (0..many).map(one).collect()
    }

    // Runs it once. `wants` are the names of what it should give back.
    pub fn run(&self, takes: &[(&str, &Tensor)], wants: &[&str]) -> Result<Vec<Tensor>, String> {
        let api = &self.of.api;
        let given: Result<Vec<_>, String> = takes.iter().map(|(n, t)| self.given(n, t)).collect();
        let given = given?;
        let (names, outs): (Vec<_>, Vec<_>) = (
            takes.iter().map(|(n, _)| name(n)).collect(),
            wants.iter().map(|n| name(n)).collect(),
        );
        let text = |all: &[CString]| all.iter().map(|n| n.as_ptr()).collect::<Vec<Name>>();
        let (names, outs) = (text(&names), text(&outs));
        let values: Vec<Any> = given.iter().map(|(v, _)| v.it).collect();
        let mut got = vec![null_mut(); outs.len()];
        api.ok(unsafe {
            api.get::<Run>(RUN)(
                self.session,
                null_mut(),
                names.as_ptr(),
                values.as_ptr(),
                values.len(),
                outs.as_ptr(),
                outs.len(),
                got.as_mut_ptr(),
            )
        })?;
        let own = |it| Own {
            api,
            it,
            release: RELEASE_VALUE,
        };
        let got: Vec<Own> = got.into_iter().map(own).collect();
        got.iter().map(|v| self.read(v.it)).collect()
    }

    // INVARIANT: the value only points at the bytes, so both stay together.
    fn given(&self, name: &str, t: &Tensor) -> Result<(Own<'_>, Vec<u8>), String> {
        let api = &self.of.api;
        let kind = self.takes.get(name);
        let (kind, ways) = kind.ok_or_else(|| format!("The model takes nothing called {name}."))?;
        if t.shape.iter().product::<i64>() != t.data.len() as i64 {
            return Err(format!("{name} has the wrong size."));
        }
        // A single number may be wanted with or without a shape around it.
        let one = vec![1; *ways];
        let shape = if t.data.len() == 1 { &one } else { &t.shape };
        let mut bytes = kind.bytes(&t.data);
        let value = api.own(RELEASE_VALUE, |to| unsafe {
            api.get::<CreateTensor>(CREATE_TENSOR)(
                self.of.memory,
                bytes.as_mut_ptr().cast(),
                bytes.len(),
                shape.as_ptr(),
                shape.len(),
                *kind as i32,
                to,
            )
        })?;
        Ok((value, bytes))
    }

    fn read(&self, value: Any) -> Result<Tensor, String> {
        let api = &self.of.api;
        unsafe {
            let shape = api.own(RELEASE_SHAPE, |to| api.get::<Of>(TENSOR_SHAPE)(value, to))?;
            let mut many = 0;
            api.ok(api.get::<Count>(ELEMENT_COUNT)(shape.it, &mut many))?;
            let data = api.made(|to| api.get::<Of>(TENSOR_DATA)(value, to))?;
            Ok(Tensor {
                shape: vec![many as i64],
                data: api.kind(shape.it)?.numbers(data.cast(), many),
            })
        }
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe { self.of.api.get::<Release>(RELEASE_SESSION)(self.session) }
    }
}

// The library itself: its table of functions, and what it makes.
use super::numbers::Of as Kind;
use super::table::*;
use libloading::Library;
use std::ffi::{c_void, CStr, CString};
use std::path::Path as File;
use std::ptr::{null, null_mut};
use std::rc::Rc;

const ERRORS_ONLY: i32 = 3;
const ARENA: i32 = 1;
const USUAL: i32 = 0;
const CARD: &str = "WebGpuExecutionProvider";
// Its usual way over Direct3D uses a preview of it where Windows is in developer mode, and that one fails on NVIDIA
// cards.
const VULKAN: (&str, &str) = ("dawnBackendType", "Vulkan");
const VULKAN_LIBRARY: &str = "vulkan-1.dll";

pub struct Api {
    table: *const *const c_void,
    _library: Library,
}

pub struct Runtime {
    pub env: Any,
    pub memory: Any,
    // The graphics cards it can use. Without one the processor does the work.
    pub cards: Vec<Any>,
    // INVARIANT: the part for the card does not find Vulkan by itself, only when it is loaded already.
    vulkan: Option<Library>,
    // INVARIANT: last, so that the library is there until all of it is released.
    pub api: Api,
}

// Things the library has made, released when this goes.
pub struct Own<'a> {
    pub api: &'a Api,
    pub it: Any,
    pub release: usize,
}

impl Drop for Own<'_> {
    fn drop(&mut self) {
        if !self.it.is_null() {
            unsafe { self.api.get::<Release>(self.release)(self.it) }
        }
    }
}

pub fn name(s: &str) -> CString {
    CString::new(s).unwrap_or_default()
}

pub fn wide(p: &File) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain([0]).collect()
}

impl Api {
    // INVARIANT: `F` is the type that the header gives for the function at this place.
    pub unsafe fn get<F: Copy>(&self, at: usize) -> F {
        std::mem::transmute_copy(&*self.table.add(at))
    }

    pub fn ok(&self, s: Status) -> Result<(), String> {
        if s.is_null() {
            return Ok(());
        }
        unsafe {
            let why = CStr::from_ptr(self.get::<Message>(ERROR_MESSAGE)(s));
            let why = why.to_string_lossy().into_owned();
            self.get::<Release>(RELEASE_STATUS)(s);
            Err(why)
        }
    }

    // What a function gives back through its last argument.
    pub fn made(&self, call: impl FnOnce(*mut Any) -> Status) -> Result<Any, String> {
        let mut out = null_mut();
        self.ok(call(&mut out))?;
        Ok(out)
    }

    pub fn own(
        &self,
        release: usize,
        call: impl FnOnce(*mut Any) -> Status,
    ) -> Result<Own<'_>, String> {
        let it = self.made(call)?;
        Ok(Own {
            api: self,
            it,
            release,
        })
    }

    pub fn kind(&self, tensor: Any) -> Result<Kind, String> {
        let mut n = 0;
        self.ok(unsafe { self.get::<Element>(ELEMENT)(tensor, &mut n) })?;
        Kind::read(n).ok_or_else(|| format!("The model has numbers of kind {n}."))
    }
}

impl Runtime {
    // `card` is the library that lets it work on the graphics card, if there is room for it there.
    pub fn open(library: &File, card: Option<&File>) -> Result<Rc<Runtime>, String> {
        unsafe {
            let own = Library::new(library).map_err(|e| e.to_string())?;
            let base = own
                .get::<GetBase>(b"OrtGetApiBase")
                .map_err(|e| e.to_string())?();
            let table = ((*base).table)(VERSION);
            if table.is_null() {
                return Err("This ONNX Runtime is too old.".into());
            }
            let api = Api {
                table,
                _library: own,
            };
            let id = name("tcursor");
            let env =
                api.made(|to| api.get::<CreateEnv>(CREATE_ENV)(ERRORS_ONLY, id.as_ptr(), to))?;
            let memory = api.made(|to| api.get::<CpuMemory>(CPU_MEMORY)(ARENA, USUAL, to))?;
            let cards = card.and_then(|c| cards(&api, env, c).ok());
            Ok(Rc::new(Runtime {
                env,
                memory,
                cards: cards.unwrap_or_default(),
                vulkan: card.and_then(|_| vulkan()),
                api,
            }))
        }
    }

    pub fn on_card(&self) -> bool {
        !self.cards.is_empty()
    }

    // How it is to work on the card.
    pub fn options(&self) -> Vec<[CString; 2]> {
        let own = self.vulkan.iter().map(|_| [name(VULKAN.0), name(VULKAN.1)]);
        own.collect()
    }
}

// The one that came with the driver, never one that lies beside the program.
fn vulkan() -> Option<Library> {
    let windows = std::env::var_os("SystemRoot")?;
    let own = File::new(&windows).join("System32").join(VULKAN_LIBRARY);
    unsafe { Library::new(own) }.ok()
}

unsafe fn cards(api: &Api, env: Any, library: &File) -> Result<Vec<Any>, String> {
    let (id, path) = (name(CARD), wide(library));
    api.ok(api.get::<Register>(REGISTER_LIBRARY)(
        env,
        id.as_ptr(),
        path.as_ptr(),
    ))?;
    let (mut all, mut many) = (null(), 0);
    api.ok(api.get::<Devices>(DEVICES)(env, &mut all, &mut many))?;
    let all = (0..many).map(|i| *all.add(i));
    let fits = |d: &Any| CStr::from_ptr(api.get::<DeviceName>(DEVICE_NAME)(*d)) == id.as_c_str();
    // One is enough. The first is the one Windows likes best.
    Ok(all.filter(fits).take(1).collect())
}

impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe {
            self.api.get::<Release>(RELEASE_MEMORY)(self.memory);
            self.api.get::<Release>(RELEASE_ENV)(self.env);
        }
    }
}

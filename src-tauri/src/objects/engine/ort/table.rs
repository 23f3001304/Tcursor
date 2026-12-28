use std::ffi::{c_char, c_int, c_void};

// The functions of ONNX Runtime lie in one long table. Its order never changes, new ones are only added at the end.
// INVARIANT: these places and types are those of `struct OrtApi` in its header `onnxruntime_c_api.h`.
pub const ERROR_MESSAGE: usize = 2;
pub const CREATE_ENV: usize = 3;
// From the bytes of a file.
pub const CREATE_SESSION: usize = 8;
pub const RUN: usize = 9;
pub const CREATE_OPTIONS: usize = 10;
pub const KEEP_NO_MEMORY: usize = 19;
pub const THREADS: usize = 24;
pub const INPUT_COUNT: usize = 30;
pub const INPUT_TYPE: usize = 33;
pub const INPUT_NAME: usize = 36;
pub const CREATE_TENSOR: usize = 49;
pub const TENSOR_DATA: usize = 51;
pub const TENSOR_OF_TYPE: usize = 55;
pub const ELEMENT: usize = 60;
pub const WAYS: usize = 61;
pub const ELEMENT_COUNT: usize = 64;
pub const TENSOR_SHAPE: usize = 65;
pub const CPU_MEMORY: usize = 69;
pub const FREE: usize = 76;
pub const ALLOCATOR: usize = 78;
pub const RELEASE_ENV: usize = 92;
pub const RELEASE_STATUS: usize = 93;
pub const RELEASE_MEMORY: usize = 94;
pub const RELEASE_SESSION: usize = 95;
pub const RELEASE_VALUE: usize = 96;
pub const RELEASE_TYPE: usize = 98;
pub const RELEASE_SHAPE: usize = 99;
pub const RELEASE_OPTIONS: usize = 100;
pub const REGISTER_LIBRARY: usize = 301;
pub const DEVICES: usize = 303;
pub const ADD_DEVICES: usize = 304;
pub const DEVICE_NAME: usize = 312;

// The first version of the table that has all of these.
pub const VERSION: u32 = 22;

pub type Any = *mut c_void;
pub type Status = *mut c_void;
pub type Name = *const c_char;
pub type Path = *const u16;

#[repr(C)]
pub struct Base {
    pub table: unsafe extern "system" fn(u32) -> *const *const c_void,
    pub version: unsafe extern "system" fn() -> Name,
}

pub type GetBase = unsafe extern "system" fn() -> *const Base;
pub type Message = unsafe extern "system" fn(Status) -> Name;
pub type CreateEnv = unsafe extern "system" fn(c_int, Name, *mut Any) -> Status;
pub type Create = unsafe extern "system" fn(*mut Any) -> Status;
pub type Set = unsafe extern "system" fn(Any) -> Status;
pub type Threads = unsafe extern "system" fn(Any, c_int) -> Status;
pub type CreateSession =
    unsafe extern "system" fn(Any, *const c_void, usize, Any, *mut Any) -> Status;
pub type CpuMemory = unsafe extern "system" fn(c_int, c_int, *mut Any) -> Status;
pub type CreateTensor =
    unsafe extern "system" fn(Any, Any, usize, *const i64, usize, c_int, *mut Any) -> Status;
pub type Run = unsafe extern "system" fn(
    Any,
    Any,
    *const Name,
    *const Any,
    usize,
    *const Name,
    usize,
    *mut Any,
) -> Status;
// Something of one thing: its data, or its shape.
pub type Of = unsafe extern "system" fn(Any, *mut Any) -> Status;
pub type Count = unsafe extern "system" fn(Any, *mut usize) -> Status;
pub type Element = unsafe extern "system" fn(Any, *mut c_int) -> Status;
pub type NthOf = unsafe extern "system" fn(Any, usize, *mut Any) -> Status;
pub type NthName = unsafe extern "system" fn(Any, usize, Any, *mut Any) -> Status;
pub type Free = unsafe extern "system" fn(Any, Any) -> Status;
pub type Register = unsafe extern "system" fn(Any, Name, Path) -> Status;
pub type Devices = unsafe extern "system" fn(Any, *mut *const Any, *mut usize) -> Status;
pub type AddDevices = unsafe extern "system" fn(
    Any,
    Any,
    *const Any,
    usize,
    *const Name,
    *const Name,
    usize,
) -> Status;
pub type DeviceName = unsafe extern "system" fn(Any) -> Name;
pub type Release = unsafe extern "system" fn(Any);

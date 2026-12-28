use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle};
use windows::Win32::Foundation::{SetHandleInformation, HANDLE, HANDLE_FLAGS, HANDLE_FLAG_INHERIT};
use windows::Win32::System::Console::{
    GetStdHandle, SetStdHandle, STD_ERROR_HANDLE, STD_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
};

// What a library written in C prints goes through a number of its own. That one keeps the pipe it began with, whatever
// the handles above say.
const C_OUTPUT: i32 = 1;

extern "C" {
    fn _open_osfhandle(handle: isize, how: i32) -> i32;
    fn _dup2(from: i32, to: i32) -> i32;
}

fn nothing() -> io::Result<std::os::windows::io::RawHandle> {
    let file = OpenOptions::new().read(true).write(true).open("NUL")?;
    Ok(file.into_raw_handle())
}

fn take(which: STD_HANDLE) -> io::Result<File> {
    let handle = unsafe { GetStdHandle(which) }?;
    if handle.is_invalid() || handle.0.is_null() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no pipe"));
    }
    Ok(unsafe { File::from_raw_handle(handle.0) })
}

// INVARIANT: the two pipes carry a protocol. After this nothing else can reach them: a stray
// `println!` goes where errors go, what a library in C prints goes nowhere, a child process reads
// nothing, and no child inherits them.
pub fn own() -> io::Result<(File, File)> {
    let (input, first) = (take(STD_INPUT_HANDLE)?, take(STD_OUTPUT_HANDLE)?);
    let output = first.try_clone()?;
    unsafe {
        for pipe in [&input, &first] {
            let pipe = HANDLE(pipe.as_raw_handle());
            SetHandleInformation(pipe, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0))?;
        }
        SetStdHandle(STD_INPUT_HANDLE, HANDLE(nothing()?))?;
        SetStdHandle(STD_OUTPUT_HANDLE, GetStdHandle(STD_ERROR_HANDLE)?)?;
        // INVARIANT: it closes the first handle, so that must not be closed here as well.
        let _ = first.into_raw_handle();
        _dup2(_open_osfhandle(nothing()? as isize, 0), C_OUTPUT);
    }
    Ok((input, output))
}

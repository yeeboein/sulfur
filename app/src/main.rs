//! Sulfur's window. All the real work happens in `sulfur-core`; see docs/ARCHITECTURE.md.

mod backend;

use std::ffi::{c_char, c_int, CString};

extern "C" {
    fn sulfur_run(argc: c_int, argv: *mut *mut c_char) -> c_int;
}

fn main() {
    let args: Vec<CString> = std::env::args().map(|a| CString::new(a).expect("arguments have no NUL")).collect();
    let mut pointers: Vec<*mut c_char> = args.iter().map(|a| a.as_ptr().cast_mut()).collect();
    pointers.push(std::ptr::null_mut());
    // SAFETY: argv is NULL-terminated and outlives the call, which returns when the app closes.
    let code = unsafe { sulfur_run(args.len() as c_int, pointers.as_mut_ptr()) };
    std::process::exit(code);
}

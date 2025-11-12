
use core::ffi::{c_char, c_int, CStr};
// use std::ffi::{c_char, c_int, CStr};


#[repr(C)]
#[derive(Debug)]
struct Payload {
    name: *const c_char,
    id: c_int,
    len: c_int,
}

extern "C" {
    fn mystery_c_function(x: c_int) -> Payload;
}


fn main() {

    let p = unsafe { mystery_c_function(5) };
    let name = unsafe { CStr::from_ptr(p.name) };
    println!("{:?}", p);
    println!("{:?}", name);
}

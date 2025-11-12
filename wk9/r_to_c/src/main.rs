use core::ffi::c_int;

fn main() {
    let _x: c_int = 3;

    println!("{}", std::mem::size_of::<c_int>());
    println!("{}", std::mem::size_of::<i32>());
}
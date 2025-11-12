use std::i32;
use std::ffi::c_int;
static mut COUNTER: i32 = 0;


#[no_mangle]
pub extern "C" fn r_mystery_function(a: c_int) -> c_int {
    println!("r: thanks for the {a} suckers!");

    // Safe cause shut up
    unsafe {
        COUNTER += 1;
        a.pow(COUNTER as u32)
    }
}
#[no_mangle]
pub extern "C" fn r_mystery_function2() {

    // Safe cause shut up
    unsafe {
        println!("r: ::caught:: {COUNTER}!",);
        COUNTER += 1;
    }


}


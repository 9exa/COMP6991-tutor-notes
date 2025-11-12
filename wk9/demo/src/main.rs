use std::sync::Mutex;



union U {
    a: i32,
    b: f64,
}


static COUNTER: Mutex<i32> = Mutex::new(8);

fn main() {
    let mut a = 32;
    let mut u = U { a: 13 };
    u.b = 323.232;
    
    unsafe {
        println!("{}", u.a); 
    };


}
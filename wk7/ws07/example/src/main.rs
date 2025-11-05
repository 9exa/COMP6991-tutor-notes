macro_rules! greet {
    ($a:ty) => {{
        let v = Vec::<$a>::with_capacity(10);
        v
    }};
    ($($i:ident)* $j:ident) => {};
    () => {
        println!("hello {}", "Nothing");
    };
}

fn main() {
    greet!();

    let with_10 = greet!(i32);
}


use std::ops::Add;
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
    ($x:ident, $($ys:ident),*) => {
        $(
            $ys
        )*;
    }
}

macro_rules! assert_sum {
    // ($a:lit, $b:lit, $c:lit, $total:expr) => {
    //     $a + $b + $c;
    //     assert_eq!($a + $b + $c, $total);
    // }
    ($total:expr, $($a:expr),+) => {
        assert_eq!($($a +)+, $total);
    }
}

macro_rules! vec_impl {
    ($name:ident, $type:ty, $($field:ident),*) => {
        #[derive(Debug, Clone, Copy)]
        struct $name {
            $($field: $type,)* 
        }

        impl $name {
            fn new($($field: $type),*) -> Self {
                $name {
                    $($field,)*
                }
            }
        }

        impl Add for $name {
            type Output = Self;

            fn add(self, other: Self) -> Self {
                $name {
                    $($field: self.$field + other.$field,)*
                }
            }
        }
    };
}

vec_impl!(Vec2, f32, x, y);

fn main() {
    println!("Hello, world!");
    let v = Vec2::new(1.0, 2.0);
    let u = Vec2::new(1.0, 2.0);

    let w = v + u;

    println!("{:?} + {:?} = {:?}", v, u, w);

    assert_sum!(18, 5, 6, 7);
}

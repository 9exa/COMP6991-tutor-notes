use bmp::{Image, Pixel};
use bevy::prelude::*;

fn do_something(s: &mut String) -> ()
{
}

#[derive(Component, Default)]
struct GameObject {
    pub pos_x: f32,
    pub pos_y: f32,
}

fn my_system(mut command: Command, ) {
    command
}

fn main() {
    let world = World::new();


    let p = Pixel::new(255, 255, 255);
    let mut q  =Pixel::new(255, 255, 255);

    q.r = 122;

    let mut s = String::from("adsads");

    do_something(&mut s);

    let v = String::from("prefix") + s.as_str();

    
}

use bmp::{Image, Pixel};

enum Color {
    Red,
    Green,
    Blue,
    Other(u8)
}

fn changed(p: Pixel) -> Pixel {
    Pixel::new(
        p.r,
        255 - p.g,
        p.b
    )
}

fn change(p: &mut Pixel) {
    p.g = 255 - p.g;
}

fn main() {
    let c = Color::Other(3);

    let Color::Other(s) = c else {
        panic!("Not Other");
    };

    let a = {
        let x = 2;
        x * 2
    };
    

    let mut a;
    let x = String::from("k");
    a = x + "suffix";

    let a = "sadas";
    let v = Vec::new()

    let path = std::env::args().nth(1).expect("You must provide a path.");
    let operation = std::env::args().nth(2).expect("You must provide an operation.");
    if operation.as_str() == "pixel" {
        draw_pixel(path.as_str());
    } else if operation.as_str() == "something_else" {
        // Add more cases here!
    } else {
        eprintln!("The operation {operation} was not recognised!");
    }
}

fn draw_pixel(path: &str) {
    let mut image = Image::new(100, 100);
    image.set_pixel(50, 50, Pixel::new(255, 255, 255));
    image.save(path).expect("This should save correctly.");
}

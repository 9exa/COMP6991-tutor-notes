struct Dog {}

struct BlueWhale {}

impl Dog {
    fn digest(&self) {
        println!("Yum. Woof");
    }
}
impl BlueWhale {
    fn digest(&self) {
        println!("Yum. UUAUUUAAAAGGHHHGH");
    }
}

enum Animal {
    Dog(Dog),
    BlueWhale(BlueWhale),
}

impl Animal {
    fn digest(&self) {
        match self {
            Animal::Dog(dog) => dog.digest(),
            Animal::BlueWhale(dog) => dog.digest(),
        }
    }
}

fn main() {
    // make a vec of Animals (dog, Whale)
    // iterat through it
    // digest
    let v: Vec<Animal> = vec![Animal::Dog(Dog {})];
}

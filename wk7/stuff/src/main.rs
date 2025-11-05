
struct Counter {
    count: i32,
}

impl Counter {
    fn new() -> Self {
        Counter { count: 0 }
    }

    fn increment(&mut self) {
        self.count += 1;
    }

    fn get_count(&self) -> i32 {
        self.count
    }
}

fn call_mut<F>(mut f: F)
where
    F: Fn(),
{
    f();
}

fn main() {
    let mut counter = Counter::new();
    let mut f = || {
        counter.increment();
        println!("Count: {}", counter.get_count());
    };
    call_mut(f);
    Vec
}
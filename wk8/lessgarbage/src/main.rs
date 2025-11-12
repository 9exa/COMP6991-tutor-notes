use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const NUM_THREAD: usize = 4;
const COUNT_LIMIT: usize = 1000000;

static mut G_COUNTER: usize = 0;

struct Rc2 {
    count: usize,
    pointer: *mut usize,
}

fn main() {
    // count_test("single thread", count_single);
    // count_test("multiple threads unsafe", count_unsafe);
    count_test("multiple threads safe", count);
}

fn count_test(label: &str, f: impl FnOnce() -> usize) {
    let start = Instant::now();
    let total = f();
    let duration = start.elapsed();
    println!("{} took: {:?}. Total: {}", label, duration, total);
}

fn count_single() -> usize {
    let mut counter = 0;
    for t in 0..NUM_THREAD {
        for i in 0..COUNT_LIMIT {
            counter += 1;
        }
    }
    counter
}

fn count_unsafe() -> usize {
    let mut handles = vec![];
    let mut couter = 0;
    for _ in 0..NUM_THREAD {
        let handle = thread::spawn(|| {
            let mut i: usize = 0;
            for _ in 0..COUNT_LIMIT {
                i += 1;
            }
            return i;
        });
        handles.push(handle);
    }
    for handle in handles {
        couter += handle.join().unwrap();
    }
    unsafe { couter }
}

fn count() -> usize {
    let (sender, receiver) = mpsc::channel();
    let mut count = 0;

    // Spawn off an expensive computation
    for _ in 0..NUM_THREAD {
        let sender = sender.clone();
        thread::spawn(move || {
            let mut local_count = 0;
            for _ in 0..COUNT_LIMIT {
                local_count += 1;
            }

            sender.send(local_count).unwrap();
        });
    }
    // drop(sender);
    while let Ok(i) = receiver.recv() {
        count += i;
    }
    count
}

fn count_scope() -> usize {
    let counter = Rc::new(Mutex::new(0usize));
    let mut handles = vec![];
    for _ in 0..NUM_THREAD {
        let counter = Rc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..COUNT_LIMIT {
                let mut num = counter.lock().unwrap();
                *num += 1;
            }
        });
        handles.push(handle);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let result = *counter.lock().unwrap();
    result
}

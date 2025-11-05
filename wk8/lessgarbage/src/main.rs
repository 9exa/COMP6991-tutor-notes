use std::thread;
use std::sync::{Arc, Mutex};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const NUM_THREAD: usize = 4;
const COUNT_LIMIT: usize = 1000000;

static mut G_COUNTER: usize = 0;

fn main() {
    count_test("single thread", count_single);
    count_test("multiple threads unsafe", count_unsafe);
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
    for t in 0..NUM_THREAD{
        for i in 0..COUNT_LIMIT {
            counter += 1;
        }
    }
    counter
}

fn count_unsafe() -> usize {
    let mut handles = vec![];
    for _ in 0..NUM_THREAD {
        let handle = thread::spawn(|| {
            for _ in 0..COUNT_LIMIT {
                unsafe {
                    G_COUNTER += 1;
                }
            }
        });
        handles.push(handle);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    unsafe { G_COUNTER }
}

fn count() -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let mut handles = vec![];
    for _ in 0..NUM_THREAD {
        let counter = Arc::clone(&counter);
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


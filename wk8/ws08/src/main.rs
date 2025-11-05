use rand::Rng;

use std::sync::mpsc;
use std::thread;
use std::time::Instant;

struct ParallelIterator {
    iter: Vec<i32>
}

const CHUNK_SIZE: usize = 77721;

impl ParallelIterator {
    fn find(&self, search_for: i32) -> Option<usize> {
        // TODO
        // let (tx, rx) = mpsc::channel();
        // let chunks = self.iter.chunks(CHUNK_SIZE);
        // println!("chunks.len: {:?}", chunks.size_hint());
        // for (chunk_idx, chunk) in self.iter.chunks(CHUNK_SIZE).enumerate() {
        //     let chunk = chunk.to_vec();
        //     let tx = tx.clone();

        //     thread::spawn(move || {
        //         let find = chunk.iter().position(|&x| x == search_for);
        //         if let Some(i) = find {
        //             let _ = tx.send(i + chunk_idx * CHUNK_SIZE);
        //         };
        //     });
            
        // }

        // drop(tx);

        // while let Ok(r) = rx.recv() {
        //     return Some(r);
        // }
        // None
        let chunks = self.iter.chunks(CHUNK_SIZE);

        thread::scope(|s| {
            for (chunk_idx, chunk) in chunks.enumerate() {
                s.spawn(|| {
                    if let Some(i) = chunk.iter().position(|&x| x == search_for) {
                        return Some(i);
                    }
                })
            }
            None;
        });

    }

    fn find_all(&self, search_for: i32) -> Vec<usize> {
        // TODO
        vec![]
    }

    fn map(&self /*you will need to add the argument here*/) -> Vec<i32> {
        // TODO
        vec![]
    }

}

trait IntoParIter {
    fn into_par_iter(self) -> ParallelIterator;
}

impl IntoParIter for Vec<i32> {
    fn into_par_iter(self) -> ParallelIterator {
        ParallelIterator { iter: self }
    }
}

fn time<T>(test_name: &str, data: T, f: impl Fn(T) -> ()) {
    let before = Instant::now();
    f(data);
    println!("Test {test_name}: {:.2?}", before.elapsed());
}


fn main() {
    let test_length = 1000000;
    let find_index = 77722;

    let mut nums: Vec<i32> = vec![0, 1].repeat(test_length / 2);
    nums[find_index] = 2;
    nums[find_index + 100] = 2;
    nums[find_index + 1000] = 2;

    time("find_normal", nums.clone(), |nums| {
        let mut iter = nums.into_iter();
        assert_eq!(iter.position(|i| i == 2), Some(find_index));
    });

    time("find_parallel", nums.clone(), |nums| {
        let iter = nums.into_par_iter();
        assert_eq!(iter.find(2), Some(find_index));
    });
}

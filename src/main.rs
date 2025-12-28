use std::collections::{HashSet, VecDeque};
use std::iter::once;
use std::sync::{Arc, Mutex};

/// The shared backend that holds all items
struct PoolBackend<T> {
    items: Mutex<VecDeque<T>>,
}

/// The funnel - can be cloned and passed around to add items back to the pool
#[derive(Clone)]
pub struct PoolFunnel<T> {
    backend: Arc<PoolBackend<T>>,
}

impl<T> PoolFunnel<T> {
    /// Pour an item into the pool through this funnel
    pub fn pour(&self, item: T) {
        self.backend.items.lock().unwrap().push_front(item);
    }
}

/// The pool iterator - drains from the bottom
pub struct PoolIterator<T> {
    backend: Arc<PoolBackend<T>>,
}

impl<T> Iterator for PoolIterator<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.backend.items.lock().unwrap().pop_back()
    }
}

/// The main pool structure
pub struct Pool<T> {
    backend: Arc<PoolBackend<T>>,
}

impl<T> Pool<T> {
    pub fn new(items: Vec<T>) -> Self {
        Pool {
            backend: Arc::new(PoolBackend {
                items: Mutex::new(VecDeque::from(items)),
            }),
        }
    }

    /// Get a funnel for pouring items back into the pool
    pub fn funnel(&self) -> PoolFunnel<T> {
        PoolFunnel {
            backend: Arc::clone(&self.backend),
        }
    }
}

impl<T> IntoIterator for Pool<T> {
    type Item = T;
    type IntoIter = PoolIterator<T>;

    fn into_iter(self) -> Self::IntoIter {
        PoolIterator {
            backend: self.backend,
        }
    }
}

fn reverse_collatz(num: u128) -> impl Iterator<Item = u128> {
    once(num*2).chain(once((num - 1)/3).filter(move |n| n*3 + 1 == num && n%2 != 0))
}

// Example usage to reverse the collatz map to find all integers with a breadth first search
fn main() {
    let mut covered = HashSet::new();
    covered.insert(1);
    let pool = Pool::new(vec![1]);
    let funnel = pool.funnel();
    for item in pool {
        println!("Found: {item}");
        for revd in reverse_collatz(item) {
            if covered.insert(revd) {
                funnel.pour(revd);
            }
        }
    }
}

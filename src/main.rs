use std::collections::VecDeque;
use std::iter::once;
use std::sync::{Arc, Mutex};

use crate::interval_tracking::Intervals;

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

// intentionally ignores repeated 1,2,4, by filtering out 1 appearing as (num - 1)/3
fn reverse_collatz(num: u128) -> impl Iterator<Item = u128> {
    once(num*2).chain(once((num - 1)/3).filter(move |n|n!=&1 && n*3 + 1 == num && n%2 != 0))
}

mod interval_tracking {
    use std::{collections::{HashSet}, hash::Hash};

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct Interval {
        start: u128,
        end: u128
    }

    impl Interval {
        fn singleton(num: u128) -> Self {
            Self {
                start: num,
                end: num
            }
        }

        fn incremented(&self) -> Self{
            Self {
                start: self.start,
                end: self.end + 1
            }
        }

        fn decremented(&self) -> Self {
            Self {
                start: self.start - 1,
                end: self.end
            }
        }
    }

    #[derive(Debug)]
    pub struct Intervals(HashSet<Interval>,u128);

    impl Intervals {
        pub fn new() -> Self {
            Self(HashSet::new(),0)
        }

        pub fn insert(&mut self, num: u128) -> bool {
            let mut change_start = None;
            let mut change_end = None;
            for int in self.0.iter() {
                if int.start <= num && num <= int.end {
                    return false
                }
                if num + 1 == int.start {
                    change_start = Some(int.clone());
                    if change_end.is_some() {
                        break
                    }
                    continue
                }
                if num - 1 == int.end {
                    change_end = Some(int.clone());
                    if change_start.is_some() {
                        break
                    }
                    continue
                }
            }
            match (change_start, change_end) {
                (Some(next_int), Some(prev_int)) => {
                    self.0.remove(&prev_int);
                    self.0.remove(&next_int);
                    self.0.insert(Interval { start: prev_int.start, end: next_int.end});
                    if prev_int.start == 1 {
                        self.1 = next_int.end;
                    }
                },
                (Some(next_int), None) => {
                    self.0.remove(&next_int);
                    self.0.insert(next_int.decremented());
                },
                (None, Some(prev_int)) => {
                    self.0.remove(&prev_int);
                    self.0.insert(prev_int.incremented());
                    if prev_int.start == 1 {
                        self.1 = prev_int.incremented().end;
                    }
                },
                (None, None) => {
                    self.0.insert(Interval::singleton(num));
                    if num == 1 {
                        self.1 = 1;
                    }
                },
            }
            true
        }

        pub fn found_up_to(&self) -> u128 {
            self.1
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        
        #[test]
        fn test_sequential() {
            let mut intervals = Intervals::new();
            for i in 1..30 {
                intervals.insert(i);
            }
            assert_eq!(intervals.0.len(), 1);
            assert_eq!(intervals.0.iter().next(),Some(&Interval{start:1,end:29}));
            assert_eq!(intervals.found_up_to(),29);
        }

        #[test]
        fn test_joint() {
            let mut intervals = Intervals::new();
            for i in 1..3 {
                intervals.insert(i);
            }
            for i in 4..7 {
                intervals.insert(i);
            }
            assert_eq!(intervals.0.len(),2);
            assert!(intervals.0.contains(&Interval {start:1, end: 2}));
            assert!(intervals.0.contains(&Interval {start:4, end: 6}));
            assert_eq!(intervals.found_up_to(),2);

            intervals.insert(3);
            assert_eq!(intervals.0.len(),1);
            assert!(intervals.0.contains(&Interval {start:1, end: 6}));
            assert_eq!(intervals.found_up_to(),6);
        }
    }
}

// Example usage to reverse the collatz map to find all integers with a breadth first search
fn main() {
    let mut covered = Intervals::new();
    let mut previous = 0;
    let pool = Pool::new(vec![1]);
    let funnel = pool.funnel();
    for item in pool {
        covered.insert(item);
        let found = covered.found_up_to();
        if found > previous {
            println!("Found up to{found}");
            previous = found;
        }
        for revd in reverse_collatz(item) {
            funnel.pour(revd);
        }
    }
}

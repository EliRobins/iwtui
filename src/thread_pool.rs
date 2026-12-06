use std::{
    thread::{self, JoinHandle},
    mem,
};

pub struct ThreadPool<T> {
    pub threads: Vec<Option<thread::JoinHandle<T>>>,
    pub capacity: usize,
    pub length: usize,
}

#[allow(dead_code)]
impl<T> ThreadPool<T>
where T: Send + 'static {
    pub fn new(capacity: usize) -> Self {
        let mut threads: Vec<Option<thread::JoinHandle<T>>> = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            threads.push(None);
        }
        Self {
            threads,
            capacity,
            length: 0,
        }
    }

    // returns the index of the first open spot in the threads vector as the id of the spawned thread
    pub fn spawn<F>(&mut self, f: F) -> Option<usize>
    where
        F: FnOnce() -> T + Send + 'static
    {
        if self.length == self.capacity {
            return None;
        }

        let spawned_thread = thread::spawn(f);

        self.add(spawned_thread)
    }

    pub fn add(&mut self, join_handle: JoinHandle<T>) -> Option<usize> {
        if self.length == self.capacity {
            return None;
        }

        let mut id_option = None;
        for i in 0..self.capacity {
            match self.threads.get(i) {
                Some(&None) => id_option = Some(i),
                _ => continue,
            }
        }

        let id = id_option.expect("no open slots but length is not at capacity");

        self.threads[id] = Some(join_handle);
        self.length += 1;

        Some(id)
    }

    // blocking
    pub fn join(&mut self, id: usize) -> thread::Result<Option<T>> {
        let thread_option = match self.threads.get_mut(id) {
            Some(thread) => mem::take(thread),
            None => return Ok(None),
        };

        Ok(match thread_option {
            Some(thread) => {
                self.length -= 1;
                Some(thread.join()?)
            },
            None => None,
        })
    }

    // non-blocking
    pub fn is_finished(&self, id: usize) -> Option<bool> {
        match self.threads.get(id) {
            Some(thread) => Some(thread.as_ref()?.is_finished()),
            None => None
        }
    }
}

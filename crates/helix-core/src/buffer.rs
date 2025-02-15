//! Buffer management

use std::collections::VecDeque;

pub struct Buffer {
    data: VecDeque<u8>,
    max_size: usize,
}

impl Buffer {
    pub fn new(max_size: usize) -> Self {
        Self {
            data: VecDeque::new(),
            max_size,
        }
    }

    pub fn push(&mut self, byte: u8) {
        if self.data.len() >= self.max_size {
            self.data.pop_front();
        }
        self.data.push_back(byte);
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }
}


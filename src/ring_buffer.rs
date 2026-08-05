use std::collections::VecDeque;

pub struct RingBuffer<T> {
    buffer: VecDeque<T>,
    capacidad: usize,
}

impl<T> RingBuffer<T> {
    pub fn new(capacidad: usize) -> Self {
        Self {
            buffer: VecDeque::with_capacity(capacidad),
            capacidad,
        }
    }

    pub fn push(&mut self, item: T) {
        if self.buffer.len() == self.capacidad {
            self.buffer.pop_front(); // Si se llena, expulsa el más viejo
        }
        self.buffer.push_back(item);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.buffer.pop_front()
    }

    pub fn listar(&self) -> Vec<&T> {
        self.buffer.iter().collect()
    }
}

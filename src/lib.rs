#[derive(Default, Debug)]
pub struct MedianHeap {
    min_heap: MinHeap,
    max_heap: MaxHeap,
}

impl MedianHeap {
    pub fn push(&mut self, element: i32) {
        self.max_heap.push(element);
        let t = self.max_heap.pop().unwrap();
        self.min_heap.push(t);
        let minlen = self.min_heap.len();
        let maxlen = self.max_heap.len();
        if minlen - maxlen > 1 {
            let t = self.min_heap.pop().unwrap();
            self.max_heap.push(t);
        }
    }
    pub fn peek(&self) -> Option<f64> {
        let minlen = self.min_heap.len();
        let maxlen = self.max_heap.len();
        if minlen == 0 && maxlen == 0 {
            return None;
        }
        if minlen == maxlen {
            Some((self.min_heap.peek().unwrap() + self.max_heap.peek().unwrap()) as f64 / 2.0)
        } else {
            Some(self.min_heap.peek().unwrap() as f64)
        }
    }
}

#[derive(Default, Debug)]
pub struct MaxHeap {
    data: Vec<i32>,
}

impl Heap for MaxHeap {
    fn push(&mut self, element: i32) {
        self.data.push(element);
        self.percolate_up(self.data.len() - 1);
    }

    fn pop(&mut self) -> Option<i32> {
        if self.data.is_empty() {
            return None;
        }
        let last_e = self.data.len() - 1;
        self.data.swap(0, last_e);
        let res = self.data.pop();
        self.percolate_down(0);
        res
    }

    fn percolate_up(&mut self, index: usize) {
        if index == 0 {
            return;
        }
        let mut parent_i = index >> 1;
        if (parent_i << 1) == index {
            parent_i -= 1;
        }
        if self.data[index] > self.data[parent_i] {
            self.data.swap(index, parent_i);
            self.percolate_up(parent_i);
        }
    }

    fn percolate_down(&mut self, index: usize) {
        let lci = (index << 1) + 1;
        let rci = (index << 1) + 2;
        let len = self.data.len();
        if lci >= len {
            return;
        }
        let maxi = if rci >= len || self.data[lci] > self.data[rci] {
            lci
        } else {
            rci
        };
        if self.data[index] < self.data[maxi] {
            self.data.swap(index, maxi);
            self.percolate_down(maxi);
        }
    }

    fn peek(&self) -> Option<i32> {
        self.data.first().copied()
    }
}

#[derive(Default, Debug)]
pub struct MinHeap {
    data: Vec<i32>,
}

impl MinHeap {
    pub fn len(&self) -> usize {
        self.data.len()
    }
}

impl MaxHeap {
    pub fn len(&self) -> usize {
        self.data.len()
    }
}

impl Heap for MinHeap {
    fn push(&mut self, element: i32) {
        self.data.push(element);
        self.percolate_up(self.data.len() - 1);
    }

    fn pop(&mut self) -> Option<i32> {
        if self.data.is_empty() {
            return None;
        }
        let last_e = self.data.len() - 1;
        self.data.swap(0, last_e);
        let res = self.data.pop();
        self.percolate_down(0);
        res
    }

    fn percolate_up(&mut self, index: usize) {
        if index == 0 {
            return;
        }
        let mut parent_i = index >> 1;
        if (parent_i << 1) == index {
            parent_i -= 1;
        }
        if self.data[index] < self.data[parent_i] {
            self.data.swap(index, parent_i);
            self.percolate_up(parent_i);
        }
    }

    fn percolate_down(&mut self, index: usize) {
        let lci = (index << 1) + 1;
        let rci = (index << 1) + 2;
        let len = self.data.len();
        if lci >= len {
            return;
        }
        let mini = if rci >= len || self.data[lci] < self.data[rci] {
            lci
        } else {
            rci
        };
        if self.data[index] > self.data[mini] {
            self.data.swap(index, mini);
            self.percolate_down(mini);
        }
    }

    fn peek(&self) -> Option<i32> {
        self.data.first().copied()
    }
}

pub trait Heap {
    fn push(&mut self, element: i32);
    fn pop(&mut self) -> Option<i32>;
    fn peek(&self) -> Option<i32>;
    fn percolate_up(&mut self, index: usize);
    fn percolate_down(&mut self, index: usize);
}

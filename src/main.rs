use two_heaps_find_median::{MedianHeap};

fn main() {
    let input = vec![3, 7, 5, 1, 4, 2, 9, 0, 6, 8];
    let mut median_heap = MedianHeap::default();
    for i in &input {
        median_heap.push(*i);
        println!("{}", median_heap.peek().unwrap());
    }
}

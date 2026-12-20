

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;

// let mut res = String::new();
// for line in lines {
//     res.push_str(line);
// }


#[allow(dead_code)]
pub fn exo1(lines: Vec<&str>) -> i32 {
    let mut counts = HashMap::new();
    for line in lines {
        let number = line.parse::<i32>().expect("Not a valid number");
        let count = counts.entry(number).or_insert(0u16);
        *count += 1;
    }
    let mut heap = BinaryHeap::new();
    let n = 3;
    for (key, count) in counts {
        if heap.len() < n {
            heap.push((Reverse(count), key));
            continue;
        }
        // let k = min((Reverse(count), key), heap.pop().unwrap());
        // heap.push(k);

        if (Reverse(count), key) < *heap.peek().unwrap() {
            heap.pop();
            heap.push((Reverse(count), key));
        }
    }
    let mut res = 1;
    for (_, i) in heap {
        res *= i;
    }
    res
}

#[allow(dead_code)]
pub fn exo1gold(lines: Vec<&str>) -> i32 {
    let mut counts = HashMap::new();
    for line in lines {
        let number = line.parse::<i32>().expect("Not a valid number");
        let count = counts.entry(number).or_insert(0u16);
        *count += 1;
    }
    let mut heap = BinaryHeap::new();
    let n = 3;
    for (key, count) in counts {
        if heap.len() < n {
            heap.push((count, key));
            continue;
        }
        // let k = min((Reverse(count), key), heap.pop().unwrap());
        // heap.push(k);

        if (count, key) < *heap.peek().unwrap() {
            heap.pop();
            heap.push((count, key));
        }
    }
    let mut res = 1;
    for (_, i) in heap {
        res *= i;
    }
    res
}

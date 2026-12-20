#[allow(dead_code)]
pub fn exo4(lines: Vec<&str>) -> usize {
    lines.iter().map(|x| compute_lowest(x)).sum()
}

fn compute_lowest(line: &str) -> usize {
    for n in 1..20 {
        if try_compute_n(n, line) {
            return n;
        }
    }
    0
}

fn try_compute_n(n: usize, line: &str) -> bool {
    for c in combinations(n) {
        if match_line_with_combination(c, n, line) {
            return true;
        }
    }
    false
}

fn combinations(n: usize) -> impl Iterator<Item = Vec<usize>> {
    (0..6usize.pow(n as u32)).map(move |mut x| {
        let mut res = vec![0; n];
        for i in 0..n {
            res[i] = x % 6;
            x = x / 6;
        }
        res
    })
}

fn match_line_with_combination(comb: Vec<usize>, n: usize, line: &str) -> bool {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    for (i, c) in line.chars().enumerate() {
        if c != '?' && c != colors[comb.get(i % n).unwrap().clone()] {
            return false;
        }
    }
    true
}

#[allow(dead_code)]
pub fn exo4gold(lines: Vec<&str>) -> usize {
    let mut barcode = Vec::new();
    for line in lines {
        for c in line.chars() {
            barcode.push(c);
        }
    }
    let mut res = 0;
    for n in 1..10000 {
        // println!("{}", n);
        if check(&barcode, n) {
            res = n;
            break;
        }
    }
    res
}

fn check(barcode: &Vec<char>, n: usize) -> bool {
    for i in 0..=n {
        let mut found_char = None;
        let mut index = i;
        while let Some(c) = barcode.get(index) {
            if *c != '?' {
                // println!("{}", c);
                if let Some(fc) = found_char {
                    if fc != c {
                        return false;
                    }
                } else {
                    found_char = Some(c)
                }
            }
            index += n;
        }
    }
    true
}

// pub fn exo4gold(lines: Vec<&str>) -> usize {
//     let mut barcode = Vec::new();
//     for line in lines {
//         for c in line.chars() {
//             barcode.push(c);
//         }
//     }
//     let mut shortest_instructions: Vec<Vec<char>> = Vec::new();
//     let mut current_size = 0;
//     for (i, c) in barcode.iter().enumerate() {
//         let mut new_instructions = Vec::new();
//         if *c == '?' {
//             if shortest_instructions.is_empty() {
//                 for c in ['r', 'o', 'y', 'g', 'b', 'v'] {
//                     new_instructions.push(vec![c.clone()])
//                 }
//             } else {
//                 continue;
//             }
//         }
//         for instruction in &shortest_instructions {
//             let index = i % current_size;
//             if instruction.get(index).unwrap() == c {
//                 new_instructions.push(instruction.clone());
//             }

//         }
//         if new_instructions.is_empty() {
//             if shortest_instructions.is_empty() {
//                 new_instructions.push(vec![c.clone()]);
//             } else {
//                 new_instructions = shortest_instructions
//                     .iter()
//                     .map(|x: &Vec<char>| {
//                         let mut new_instr = x.clone();
//                         new_instr.push(c.clone());
//                         new_instr
//                     })
//                     .collect()
//             }
//             // else if shortest_instructions.is_empty() {
//             //     for c in ['r', 'o', 'y', 'g', 'b', 'v'] {
//             //         new_instructions.push(vec![c.clone()])
//             //     }
//             // } else {
//             //     panic!("not supposed to do this");
//             //     new_instructions =
//             //     ['r', 'o', 'y', 'g', 'b', 'v']
//             //         .iter()
//             //         .flat_map(|x| {
//             //             let mut res = Vec::new();
//             //             res = shortest_instructions
//             //             .iter()
//             //             .map(|x: &Vec<char>| {
//             //                 let mut new_instr = x.clone();
//             //                 new_instr.push(c.clone());
//             //                 new_instr
//             //             })
//             //             .collect();
//             //             res
//             //         })
//             //         .collect()
//             // }
//         }
//         shortest_instructions = new_instructions;
//         current_size = shortest_instructions.get(0).unwrap().len();
//     }
//     current_size
// }

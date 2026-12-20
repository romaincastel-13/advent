// use std::time::{Duration, Instant};
// use std::collections::HashSet;

use std::cmp::{max, min};
use std::collections::HashSet;

#[derive(Debug)]
enum Token {
    Junk,
    Plus,
    Minus,
    Sup,
    Inf,
    Int(i64),
}

// enum Node {
//     Branch(usize),
//     Leaf(i64),
//     Dead
// }

// struct Buffers {
//     old_buffer: Vec<i64>,
//     updated_buffer: Vec<i64>,
//     // // leaves_id_old: Vec<usize>,
//     // // leaves_id_updated: Vec<usize>,
// }

#[allow(dead_code)]
pub fn exo11(lines: Vec<&str>) -> i64 {
    // let now = Instant::now();
    // println!("{}", now.elapsed().as_millis());
    lines
        .iter()
        .map(|x| x.split(' ').map(tokenize).collect())
        .fold(2026, |acc, tokens| calculate(acc, tokens))
}

#[allow(dead_code)]
pub fn exo11gold(lines: Vec<&str>) -> usize {
    // let mut leaves_id = HashSet::new();
    // leaves_id.insert(0);
    // let leaves_id_old = Vec::with_capacity(1_000_000);

    // let mut old_buffer = Vec::with_capacity(1_000_000);
    // let mut updated_buffer = Vec::with_capacity(1_000_000);
    // updated_buffer.push(2026);
    // // leaves_id_updated.push(0);
    // let initial_buffers = Buffers {
    //     old_buffer,
    //     updated_buffer,
    // };

    // let mut initial_buffers = HashSet::with_capacity(1_000_000);
    // initial_buffers.insert(2026);

    let mut initial_intervals = Vec::new();
    initial_intervals.push((2026, 2026));

    let res = lines
        .iter()
        .rev()
        .map(|x| x.split(' ').map(tokenize).collect())
        .fold(initial_intervals, iterategold);
        
    println!("{:#?}", res);

    0
}

fn tokenize(input: &str) -> Token {
    match input {
        "+" => Token::Plus,
        "-" => Token::Minus,
        ">" => Token::Sup,
        "<" => Token::Inf,
        _ => {
            if let Ok(i) = input.parse::<i64>() {
                Token::Int(i)
            } else {
                Token::Junk
            }
        }
    }
}

fn iterategold(mut from_intervals: Vec<(i64, i64)>, tokens: Vec<Token>) -> Vec<(i64, i64)> {
    let mut res = Vec::with_capacity(from_intervals.len());

    if tokens.len() != 9 {
        if let Token::Plus = tokens[3] {
            let Token::Int(i) = tokens[4] else { panic!() };
            for (frontier1, frontier2) in from_intervals.into_iter() {
                res.push((frontier1 - i, frontier2 - i));
            }
        } else if let Token::Minus = tokens[3] {
            let Token::Int(i) = tokens[2] else { panic!() };
            for (frontier1, frontier2) in from_intervals.into_iter() {
                res.push((i - frontier2, i - frontier1));
            }
        } else {
            panic!()
        }
        return res;
    }

    // std::mem::swap(&mut buff.old_buffer, &mut buff.updated_buffer);
    // buff.updated_buffer.clear();

    let Token::Int(i2) = tokens[8] else { panic!() };
    // let mut Leaves_id_to_remove = Vec::new();

    if let Token::Sup = tokens[7] {
        if let Token::Plus = tokens[3] {
            let Token::Int(i1) = tokens[4] else { panic!() };

            for (frontier1, frontier2) in from_intervals.into_iter() {
                if i1 <= 0 {
                    let nf1 = min(frontier1, i1 + i2 + 1);
                    let nf2 = max(i2, frontier2 + i1);
                    res.push((nf1, nf2));
                } else {
                    res.push((frontier1, i2));
                    res.push((i1 + i2 + 1, i1 + frontier2));
                }
            }
        } else if let Token::Minus = tokens[3] {
            let Token::Int(i1) = tokens[2] else { panic!() };
            for (frontier1, frontier2) in from_intervals.into_iter() {
                let nf2 = max(i2, i1 - i2 - 1);
                let nf1 = min(frontier1, i1 - frontier2);
                res.push((nf1, nf2));
            }
        } else {
            panic!()
        }
    } else if let Token::Inf = tokens[7] {
        if let Token::Plus = tokens[3] {
            let Token::Int(i1) = tokens[4] else { panic!() };

            for (frontier1, frontier2) in from_intervals.into_iter() {
                if i1 >= 0 {
                    let nf1 = min(frontier1 + i1, i2);
                    let nf2 = max(i2 + i1 - 1, frontier2);
                    res.push((nf1, nf2));
                } else {
                    res.push((frontier1 + i1, i2 + i1 - 1));
                    res.push((i1 + i2, frontier2));
                }
            }
        } else if let Token::Minus = tokens[3] {
            let Token::Int(i1) = tokens[2] else { panic!() };
            for (frontier1, frontier2) in from_intervals.into_iter() {
                let nf1 = min(i2, i1 - i2 + 1);
                let nf2 = max(frontier1, i1 - frontier2);
                res.push((nf1, nf2));
            }
        } else {
            panic!()
        }
    } else {
        panic!()
    }
    println!(" {} {:?} ", res.len(), tokens);
    res
}

fn calculate(x: i64, tokens: Vec<Token>) -> i64 {
    if tokens.len() == 9 {
        let Token::Int(i) = tokens[8] else { panic!() };
        if let Token::Sup = tokens[7] {
            if x <= i {
                return x;
            }
        } else if let Token::Inf = tokens[7] {
            if x >= i {
                return x;
            }
        } else {
            panic!()
        }
    }

    if let Token::Plus = tokens[3] {
        let Token::Int(i) = tokens[4] else { panic!() };
        x + i
    } else if let Token::Minus = tokens[3] {
        let Token::Int(i) = tokens[2] else { panic!() };
        i - x
    } else {
        panic!()
    }
}

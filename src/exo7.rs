use indexmap::{IndexMap, IndexSet};
use std::collections::HashMap;
use std::collections::VecDeque;

use crate::exo7::Coord::Between;

#[derive(Debug, Clone)]
enum Coord {
    AbsCoord(i32, i32),
    RelativeCoord(i32, i32, String),
    Between(String, String),
    Extend(String, String),
    #[allow(dead_code)]
    BetweenA(String, String),
    #[allow(dead_code)]
    ExtendA(String, String),
}

#[allow(dead_code)]
pub fn exo7gold(lines: Vec<&str>) -> usize {
    let mut hints: IndexMap<String, Vec<Coord>> = IndexMap::new();
    let keyword = "X";
    for line in lines {
        let mut split_line = line.split(" is ");
        let node = split_line.next().unwrap().to_string();
        let rest = split_line.next().unwrap();
        let _data = match rest {
            _ if let Some(s) = rest.strip_prefix("at ") => at_data_gold(node, s, &mut hints),
            _ if let Some(s) = rest.strip_prefix("between ") => {
                between_data_gold(node, s, &mut hints)
            }
            _ => from_data_gold(node, rest, &mut hints),
        };
        // hints.insert(node, data);
    }

    let mut _solution: Option<Coord> = None;
    let mut solved_coords = HashMap::new();
    for _ in 0..10000 {
        let Some((s, mut coords)) = hints.shift_remove_index(0) else {
            break;
        };
        // println!("{:?}", solved_coords.len());
        let mut new_coords= Vec::new();
        for coord in &coords {
            match coord {
                Coord::AbsCoord(_, _) => {
                    solved_coords.insert(s.clone(), coord.clone());
                    break;
                }
                Coord::RelativeCoord(x1, y1, a)
                    if let Some(Coord::AbsCoord(x2, y2)) = solved_coords.get(a) =>
                {
                    solved_coords.insert(s.clone(), Coord::AbsCoord(x1 + x2, y1 + y2));
                    break;
                }
                Coord::Between(a, b)
                    if let Some(Coord::AbsCoord(x1, y1)) = solved_coords.get(a)
                        && let Some(Coord::AbsCoord(x2, y2)) = solved_coords.get(b) =>
                {
                    solved_coords.insert(s.clone(), Coord::AbsCoord((x1 + x2) / 2, (y1 + y2) / 2));
                    break;
                }
                Coord::Extend(a, b)
                    if let Some(Coord::AbsCoord(x1, y1)) = solved_coords.get(a)
                        && let Some(Coord::AbsCoord(x2, y2)) = solved_coords.get(b) =>
                {
                    solved_coords.insert(s.clone(), Coord::AbsCoord(2 * x1 - x2, 2 * y1 - y2));
                    break;
                }
                Coord::Between(a, b)
                    if let Some(Coord::AbsCoord(x1, y1)) = solved_coords.get(a) =>
                {
                    let s = format!("{} - ({}, {})",a,  x1, y1);
                    new_coords.push(Coord::BetweenA(s , String::from(b)));
                }
                Coord::Between(a, b)
                    if let Some(Coord::AbsCoord(x1, y1)) = solved_coords.get(b) =>
                {
                    let s = format!("{} - ({}, {})",b,  x1, y1);
                    new_coords.push(Coord::BetweenA(String::from(a) , s));
                }
                Coord::Extend(a, b)
                    if let Some(Coord::AbsCoord(x1, y1)) = solved_coords.get(a) =>
                {
                    let s = format!("{} - ({}, {})",a,  x1, y1);
                    new_coords.push(Coord::ExtendA(s, String::from(b)));
                }
                Coord::Extend(a, b)
                    if let Some(Coord::AbsCoord(x1, y1)) = solved_coords.get(b) =>
                {
                    let s = format!("{} - ({}, {})",b,  x1, y1);
                    new_coords.push(Coord::ExtendA(String::from(a) , s));
                }
                _ => {}
            }
        }
        for c in new_coords {
            coords.push(c);
        }

        if !solved_coords.contains_key(&s) {
            hints.insert(s, coords);
        }

        if solved_coords.contains_key(keyword) {
            _solution = Some(solved_coords.get(keyword).unwrap().clone());
            break;
        }
    }

    bfs_path(&solved_coords, &hints, keyword);

    // let important_hints: Vec<(String, Vec<Coord>)> = hints.into_iter().filter(|x|x.1.len() >= 3).collect();

    // // println!("{:?}", shovel);
    // println!("{:?}", solution);
    // println!("{:?}", important_hints);
    0
}

fn bfs_path(
    solved_coords: &HashMap<String, Coord>,
    hints: &IndexMap<String, Vec<Coord>>,
    keyword: &str,
) {
    let mut solved_reached = Vec::new();
    let mut visited = HashMap::new();
    let mut to_visit = Vec::new();
    to_visit.push(String::from(keyword));
    visited.insert(String::from(keyword), Vec::new());
    while !to_visit.is_empty() {
        let mut new_nodes_to_visit = Vec::new();
        for node in &to_visit {
            for coord in hints.get(node).unwrap() {
                let neighbours = match coord {
                    Coord::RelativeCoord(_, _, s) => vec![s],
                    Coord::Between(s1, s2) => vec![s1, s2],
                    Coord::Extend(s1, s2) => vec![s1, s2],
                    _ => {Vec::new()},
                };
                for n in neighbours {
                    if visited.contains_key(n) {
                        continue;
                    }

                    let mut path= visited.get(node).unwrap().clone();
                    path.push((String::from(node), hints.get(node).unwrap().clone()));
                    if let Some(_c) = solved_coords.get(n) {
                        solved_reached.push((n, path.clone()));
                    } else {
                        new_nodes_to_visit.push(String::from(n));
                    }

                    visited.insert(String::from(n), path);
                }
            }
        }
        to_visit = new_nodes_to_visit;
    }
    // println!("{:#?}", visited);
    let extract= &solved_reached[0];
    println!("{:#?}", extract);
}

fn at_data_gold(node: String, s: &str, hints: &mut IndexMap<String, Vec<Coord>>) {
    let mut split = s.split(",");

    let x: i32 = split.next().unwrap().parse().unwrap();
    let y: i32 = split.next().unwrap().parse().unwrap();
    hints.entry(node).or_default().push(Coord::AbsCoord(x, y));
}

fn between_data_gold(node: String, s: &str, hints: &mut IndexMap<String, Vec<Coord>>) {
    let mut split = s.split(" and ");
    let a = split.next().unwrap().to_string();
    let b = split.next().unwrap().to_string();

    hints
        .entry(node.clone())
        .or_default()
        .push(Coord::Between(a.clone(), b.clone()));
    hints
        .entry(a.clone())
        .or_default()
        .push(Coord::Extend(node.clone(), b.clone()));
    hints.entry(b).or_default().push(Coord::Extend(node, a));
}

fn from_data_gold(node: String, s: &str, hints: &mut IndexMap<String, Vec<Coord>>) {
    let mut split = s.split(" from ");
    let mut c = split.next().unwrap().split(",");
    let x: i32 = c.next().unwrap().parse().unwrap();
    let y: i32 = c.next().unwrap().parse().unwrap();
    let a: String = split.next().unwrap().to_string();
    hints
        .entry(node.clone())
        .or_default()
        .push(Coord::RelativeCoord(x, y, a.clone()));
    hints
        .entry(a.clone())
        .or_default()
        .push(Coord::RelativeCoord(-x, -y, node));
}

// #[allow(dead_code)]
// pub fn exo7(lines: Vec<&str>) -> usize {
//     let mut hints = HashMap::new();
//     for line in lines {
//         let mut split_line = line.split(" is ");
//         let node = split_line.next().unwrap().to_string();
//         let rest = split_line.next().unwrap();
//         let data = match rest {
//             _ if let Some(s) = rest.strip_prefix("at ") => at_data(s),
//             _ if let Some(s) = rest.strip_prefix("between ") => between_data(s),
//             _ => from_data(rest),
//         };
//         hints.insert(node, data);
//     }
//     let shovel = hints.get("SHOVEL").unwrap();
//     let mut stack = Vec::new();
//     let mut frontier = VecDeque::new();

//     stack.push(String::from("SHOVEL"));
//     frontier.push_back("SHOVEL");

//     while let Some(current) = frontier.pop_front() {
//         match hints.get(current).unwrap() {
//             Coord::AbsCoord(_, _) => {}
//             Coord::RelativeCoord(_, _, a) => {
//                 stack.push(a.clone());
//                 frontier.push_back(a.as_str());
//             }
//             Coord::Between(a, b) => {
//                 stack.push(a.clone());
//                 frontier.push_back(a.as_str());
//                 stack.push(b.clone());
//                 frontier.push_back(b.as_str());
//             }
//         }
//     }
//     while let Some(s) = stack.pop() {
//         let old_coord = hints.get(&s).unwrap().clone();
//         let new_coord = update_coord(old_coord, &hints);
//         let coord_ref = hints.get_mut(&s).unwrap();
//         *coord_ref = new_coord;
//     }

//     // println!("{:?}", shovel);
//     // println!("{:?}", stack);
//     println!("{:?}", hints.entry(String::from("SHOVEL")));
//     0
// }

// fn update_coord(c: Coord, hints: &HashMap<String, Coord>) -> Coord {
//     match c {
//         Coord::RelativeCoord(x, y, a) => {
//             if let Coord::AbsCoord(xa, ya) = hints.get(&a).unwrap() {
//                 Coord::AbsCoord(x + xa, y + ya)
//             } else {
//                 panic!()
//             }
//         }
//         Coord::Between(a, b) => {
//             if let Coord::AbsCoord(xa, ya) = hints.get(&a).unwrap()
//                 && let Coord::AbsCoord(xb, yb) = hints.get(&b).unwrap()
//             {
//                 Coord::AbsCoord((xa + xb) / 2, (ya + yb) / 2)
//             } else {
//                 panic!()
//             }
//         }
//         Coord::AbsCoord(_, _) => c,
//     }
// }

// fn at_data(s: &str) -> Coord {
//     let mut split = s.split(",");
//     let x: i32 = split.next().unwrap().parse().unwrap();
//     let y: i32 = split.next().unwrap().parse().unwrap();
//     Coord::AbsCoord(x, y)
// }

// fn between_data(s: &str) -> Coord {
//     let mut split = s.split(" and ");
//     let a: String = split.next().unwrap().to_string();
//     let b: String = split.next().unwrap().to_string();
//     Coord::Between(a, b)
// }

// fn from_data(s: &str) -> Coord {
//     let mut split = s.split(" from ");
//     let mut c = split.next().unwrap().split(",");
//     let x: i32 = c.next().unwrap().parse().unwrap();
//     let y: i32 = c.next().unwrap().parse().unwrap();
//     let a: String = split.next().unwrap().to_string();
//     Coord::RelativeCoord(x, y, a)
// }

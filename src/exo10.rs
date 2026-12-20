use std::collections::VecDeque;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::Hash;

//29 (12) RRDLLDDDDDDRRUURRRRUURRDDDDDD
//28 (11)
//37 RDDRDDRRRRULLURRDDDUULLDDDDDDRRRRDDRR (12)
//83 DRRRRRRDDDDDDDDDDDDDUURDDRRRRUURRUULLLLUUUURRRRDDRRDDDDRRRRRDDDRDDDDDDLDLLLDDRRDDRR (12)
//460 - 444 (12?)
// 1107181488 ?
#[allow(dead_code)]
pub fn exo10gold(lines: Vec<&str>) -> usize {
    let robot_char = '@' as u8;
    let shelter_char = 'S' as u8;

    let mut count: usize = 0;
    let mut grid = Vec::new();
    let mut width = 0;
    let mut robot_groups = Vec::new();
    let mut robot_group = Vec::new();
    let mut shelters = Vec::new();
    for line in lines {
        if width == 0 {
            width = line.len()
        }
        if line.is_empty() {
            robot_groups.push((robot_group.clone(), shelters.clone(), width));
            robot_group.clear();
            shelters.clear();
            width = 0;
        }
        for c in line.chars() {
            let cu8 = c as u8;
            grid.push(cu8);
            if cu8 == robot_char {
                robot_group.push(count);
            }
            if cu8 == shelter_char {
                shelters.push(count);
            }
            count += 1;
        }
    }
    if !robot_group.is_empty() {
        robot_groups.push((robot_group.clone(), shelters.clone(), width));
    }

    // println!("{:#?}", robot_groups);
    // let mut count: usize = 1;
    let simulation_depth = 12;
    let move_sequences = generate_move_seq(simulation_depth);
    let mut result: usize = 1;
    for (robots, shelters, width) in robot_groups {
        let mut arena = Arena {
            grid: &grid,
            width: width as i32,
            distances_to_shelter: compute_distances_from_shelters(&grid, &shelters, width),
            robots,
            saved_robots: Vec::new(),
            // shelters,
            wall_char: '#' as u8,
            simulation_depth,
            move_sequences: &move_sequences,
            first_char: 0,
            result: Vec::with_capacity(16),
            solution_found: false,
        };
        arena.print();
        while !arena.solution_found {
            arena.find_and_execute_best_move();
            // arena.print();
        }
        let solution: String = arena.result.iter().map(|x| *x as char).collect();
        println!("{} - {}", solution, solution.len());

        result *= solution.len();
    }

    result
}
// 460 for last

struct Arena<'a> {
    grid: &'a Vec<u8>,
    width: i32,
    distances_to_shelter: HashMap<usize, usize>,
    robots: Vec<usize>,
    saved_robots: Vec<usize>,
    // shelters: Vec<usize>,
    wall_char: u8,
    simulation_depth: u32,
    move_sequences: &'a Vec<u8>,
    first_char: usize,
    result: Vec<u8>,
    solution_found: bool,
}

impl<'a> Arena<'a> {
    fn find_and_execute_best_move(&mut self) {
        self.save();

        // let mut scores = BTreeMap::new();

        let mut best_score = usize::MAX;
        let mut best_id = 0;
        let mut acc = 0;
        let mut id: usize = 0;

        for c in self.move_sequences.iter() {
            self.follow_move_order(*c);
            acc += 1;

            if acc % self.simulation_depth == 0 {
                let score = self.score();
                if score == 0 {
                    for k in 0..(self.simulation_depth) as usize {
                        let start = id * self.simulation_depth as usize;
                        let best_move =
                            self.move_sequences[start + k];
                        self.result.push(best_move);
                    }
                    self.solution_found = true;
                    return;
                }
                if score < best_score {
                    best_score = score;
                    best_id = id;
                }
                // scores.entry(score).or_insert(id);
                id += 1;
                self.load();
                acc = 0;
            }
        }
        self.load();
        // let (_, best_id) = scores.pop_first().unwrap(); //the least score the best
        let best_move = self.move_sequences[best_id * self.simulation_depth as usize];
        println!("move: {}", best_move as char);
        self.follow_move_order(best_move);
        self.result.push(best_move);
    }

    fn print(&self) {
        println!("{:?}", self.robots);
        // let mut line_number = 0;
        let mut print_on = false;
        let mut empty_count = 0;
        let mut empty_line = true;
        for (i, c) in self.grid.iter().enumerate() {
            if !print_on && i == self.first_char {
                print_on = true;
            }

            if i % self.width as usize == 0 && i != 0 {
                // line_number += 1;
                if print_on {
                    println!();
                }
                if empty_line {
                    empty_count += 1;
                }
                if empty_count == 2 {
                    break;
                }
                empty_line = true;
            }
            if print_on {
                let to_print = if self.robots.contains(&i) {
                    '@'
                } else if *c == b'@' || *c == b'.' {
                    // ((50 + self.distances_to_shelter[&i]) as u8) as char
                    '.'
                } else {
                    *c as char
                };
                print!("{}", to_print);
                if empty_line && *c != b'#' {
                    empty_line = false;
                }
            }
        }
        println!();
    }

    fn save(&mut self) {
        self.saved_robots = self.robots.clone();
    }

    fn load(&mut self) {
        self.robots = self.saved_robots.clone();
    }

    fn score(&self) -> usize {
        self.robots
            .iter()
            .map(|x| *self.distances_to_shelter.get(x).unwrap())
            // .map(|x| x * x)
            .sum()
    }

    fn follow_move_order(&mut self, c: u8) {
        match c {
            b'L' => self.try_move(-1),
            b'U' => self.try_move(-self.width),
            b'R' => self.try_move(1),
            b'D' => self.try_move(self.width),
            _ => panic!(),
        }
    }

    fn try_move(&mut self, dxy: i32) {
        for robot in &mut self.robots {
            let k = ((*robot) as i32 + dxy) as usize;
            if self.grid[k] != self.wall_char {
                *robot = k;
            }
        }
    }
}

fn generate_move_seq(simulation_depth: u32) -> Vec<u8> {
    let mut res = Vec::with_capacity(4usize.pow(simulation_depth + 1));
    let dir_chars = [b'L', b'U', b'R', b'D'];
    for i in 0..4usize.pow(simulation_depth) {
        let mut n = i;
        for _ in 0..simulation_depth {
            res.push(dir_chars[n % 4]);
            n /= 4;
        }
    }
    res
}

fn compute_distances_from_shelters(
    grid: &Vec<u8>,
    shelters: &Vec<usize>,
    width: usize,
) -> HashMap<usize, usize> {
    let wall_char = '#' as u8;
    // let path_char = '.' as u8;
    // let robot_char = '@' as u8;

    let mut visited = HashMap::new();
    let mut to_visit: VecDeque<(usize, usize)> = VecDeque::new();
    for s in shelters {
        visited.insert(*s, 0);
        to_visit.push_front((*s, 0));
    }
    while !to_visit.is_empty() {
        let (node, distance) = to_visit.pop_back().unwrap();
        for neighbour in neighbours(node, width) {
            if visited.contains_key(&neighbour) || grid[neighbour] == wall_char {
                continue;
            }
            to_visit.push_front((neighbour, distance + 1));
            visited.insert(neighbour, distance + 1);
        }
    }
    for (_, v) in &mut visited {
        *v = *v * *v;
    }
    visited
}

#[allow(dead_code)]
pub fn exo10(lines: Vec<&str>) -> usize {
    let robot_char = '@' as u8;
    let shelter_char = 'S' as u8;

    let mut count: usize = 0;
    let mut grid = Vec::new();
    let mut width = 0;
    let mut robot_groups = Vec::new();
    let mut robot_group = Vec::new();
    let mut shelters = Vec::new();
    for line in lines {
        if width == 0 {
            width = line.len()
        }
        if line.is_empty() {
            robot_groups.push((robot_group.clone(), shelters.clone(), width));
            robot_group.clear();
            shelters.clear();
            width = 0;
        }
        for c in line.chars() {
            let cu8 = c as u8;
            grid.push(cu8);
            if cu8 == robot_char {
                robot_group.push(count);
            }
            if cu8 == shelter_char {
                shelters.push(count);
            }
            count += 1;
        }
    }
    if !robot_group.is_empty() {
        robot_groups.push((robot_group.clone(), shelters.clone(), width));
    }
    // println!("{:#?}", robot_groups);
    let mut count: usize = 1;
    for (group, _shelters, width) in robot_groups {
        count *= group
            .iter()
            .map(|x| bfs_path(&grid, *x, width))
            .map(|r| r.unwrap().len() - 1)
            .reduce(|acc, x| acc + x)
            .unwrap();
        // println!("{:#?}", count);
    }
    count
}

fn bfs_path(grid: &Vec<u8>, from: usize, width: usize) -> Option<Vec<usize>> {
    let wall_char = '#' as u8;
    let path_char = '.' as u8;
    let shelter_char = 'S' as u8;

    let mut visited = HashSet::new();
    let mut to_visit = VecDeque::new();
    visited.insert(from);
    to_visit.push_front((from, Vec::new()));
    while !to_visit.is_empty() {
        let (node, path) = to_visit.pop_back().unwrap();
        for neighbour in neighbours(node, width) {
            if visited.contains(&neighbour) || grid[neighbour] == wall_char {
                continue;
            }
            if grid[neighbour] == path_char {
                let mut new_path = path.clone();
                new_path.push(node);
                to_visit.push_front((neighbour, new_path));
                visited.insert(neighbour);
                continue;
            }
            if grid[neighbour] == shelter_char {
                let mut new_path = path.clone();
                new_path.push(node);
                new_path.push(neighbour);
                // println!("{:#?}", new_path.len());
                return Some(new_path);
            }
        }
    }
    None
}

fn neighbours(i: usize, width: usize) -> [usize; 4] {
    [i + 1, i - 1, i + width, i - width]
}

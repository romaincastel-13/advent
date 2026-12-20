use std::collections::HashSet;
use std::collections::VecDeque;
use std::hash::Hash;

#[allow(dead_code)]
pub fn exo6(lines: Vec<&str>) -> usize {
    let mut connections_table = Vec::new();
    for line in lines {
        let mut split_line = line.split('-');
        let node: usize = split_line.next().unwrap().parse().unwrap();
        if node >= connections_table.len() {
            connections_table.extend((connections_table.len()..(node + 1)).map(|i| vec![i]));
        }
        let node_connections = split_line
            .next()
            .unwrap()
            .split(',')
            .map(|x| x.parse::<usize>().unwrap());

        for c in node_connections {
            if c >= connections_table.len() {
                connections_table.extend((connections_table.len()..(c + 1)).map(|i| vec![i]));
            }
            connections_table[c].push(node);
            connections_table[node].push(c);
        }
    }
    let corners = connections_table.iter().filter(|x| x.len() == 3);
    let mut start = VecDeque::new();
    for c in corners {
        start.push_back(c[0])
    }

    explore(start, &connections_table)
}

fn explore<'a>(start: VecDeque<usize>, connections_table: &Vec<Vec<usize>>) -> usize {
    let mut explored = HashSet::new();
    let mut to_explore = start;
    for n in &to_explore {
        explored.insert(*n);
    }
    while to_explore.len() != 1 {
        let exploree = to_explore.pop_front().unwrap();
        for link in connections_table.get(exploree).unwrap()[1..].iter() {
            if explored.contains(link) {
                continue;
            }
            to_explore.push_back(link.clone());
            explored.insert(link.clone());
        }
    }
    to_explore.pop_front().unwrap()
}

#[allow(dead_code)]
pub fn exo6gold(lines: Vec<&str>) -> usize {
    let mut connections_table = Vec::new();
    for line in lines {
        let mut split_line = line.split('-');
        let node: usize = split_line.next().unwrap().parse().unwrap();
        if node >= connections_table.len() {
            connections_table.extend((connections_table.len()..(node + 1)).map(|i| vec![i]));
        }
        let node_connections = split_line
            .next()
            .unwrap()
            .split(',')
            .map(|x| x.parse::<usize>().unwrap());

        for c in node_connections {
            if c >= connections_table.len() {
                connections_table.extend((connections_table.len()..(c + 1)).map(|i| vec![i]));
            }
            connections_table[c].push(node);
            connections_table[node].push(c);
        }
    }
    // let corners = connections_table.iter().filter(|x| x.len() == 3);
    let mut distances = [0; 3];
    for c in 1..=3 {
        let mut start = VecDeque::new();
        start.push_back(c);
        start.push_back(0);
        distances[c - 1] = exploregold(start, &connections_table, 2026);
    }

    for x in 0_usize..=100 {
        for y in 0_usize..=100 {
            if (x.abs_diff(47) + y.abs_diff(30)) == 12
                && (x.abs_diff(29) + y.abs_diff(59)) == 35
                && (x.abs_diff(56) + y.abs_diff(35)) == 16
            {
                println!("{x}, {y}");
            }
        }
    }

    // let mut set1 = HashSet::new();
    // let mut set2 = HashSet::new();
    // let mut set3 = HashSet::new();
    // for i in 0..=12 {
    //     set1.insert((47 - i, 30 + 12 - i));
    // }
    // for i in 0..=35 {
    //     set2.insert((29 + i, 59 - 35 + i));
    // }
    // for i in 0..=16 {
    //     set3.insert((56 - i, 35 + 16 - i));
    // }
    // let common: HashSet<_> = set1
    //     .intersection(&set3)
    //     .filter(|x| set2.contains(*x))
    //     .copied()
    //     .collect();

    println!("{:?}", distances);
    // println!("{:?}", common);
    0
}

fn exploregold<'a>(start: VecDeque<usize>, connections_table: &Vec<Vec<usize>>, n: usize) -> usize {
    let mut explored = HashSet::new();
    let mut to_explore = start;
    let mut distance = 0;
    for n in &to_explore {
        explored.insert(*n);
    }
    loop {
        let exploree = to_explore.pop_front().unwrap();
        if exploree == 0 {
            distance += 1;
            to_explore.push_back(0);
            continue;
        }
        if exploree == n {
            return distance;
        }
        for link in connections_table.get(exploree).unwrap()[1..].iter() {
            if explored.contains(link) {
                continue;
            }
            to_explore.push_back(link.clone());
            explored.insert(link.clone());
        }
    }
}

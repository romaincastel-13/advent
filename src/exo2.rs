#[allow(dead_code)]

pub fn exo2(lines: Vec<&str>) -> u32 {
    let mut chars = lines.get(0).unwrap().chars();
    let mut res = 0;
    let mut previous_char = 'r';
    while let Some(c) = chars.next() {
        res += distance(previous_char, c);
        previous_char = c;
        println!("{:?}", res);
    }
    res
}

fn distance(from: char, to: char) -> u32 {
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut index_from = 0;
    while pattern[index_from] != from {
        index_from += 1;
    }

    let mut index_to = 0;
    while pattern[index_to] != to {
        index_to += 1;
    }
    let mut res = index_to as i16 - index_from as i16;
    if res < 1 {
        res += 6;
    }
    res as u32
}

#[allow(dead_code)]
pub fn exo2gold(lines: Vec<&str>) -> u32 {
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];
    let order = [0, 5, 4, 3, 2, 1];
    let chars = lines.get(0).unwrap().chars();
    let mut counts = [0; 6];
    for c in chars {
        let i = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unknown"),
        };
        counts[i] += 1;
    }
    let chars = order
        .iter()
        .flat_map(|&i| std::iter::repeat_n(pattern[i], counts[i]));
    let mut res = 0;
    let mut previous_char = 'r';
    for c in chars {
        res += distance(previous_char, c);
        previous_char = c;
    }
    res
}

#[allow(dead_code)]
pub fn exo3(lines: Vec<&str>) -> u32 {
    let mut count: u32 = 0;

    let mut forest = Vec::new();
    let mut width = 0;
    for line in lines {
        if width == 0 {
            width = line.len()
        }
        for c in line.chars() {
            let is_tree = c == '#';
            forest.push(is_tree);
        }
    }
    for (i, t) in forest.iter().enumerate() {
        if !t {
            continue;
        }
        let dist_to_right_border = (width - 1 - i % width + width) % width;
        if dist_to_right_border == 0 {
            continue;
        }
        for k in i + 1..=(i + dist_to_right_border) {
            if forest.get(k) == Some(&true) && check_square(i, k, &forest, width) {
                count += 1;
            }
        }
    }
    count
}

fn check_square(i: usize, j: usize, forest: &Vec<bool>, width: usize) -> bool {
    let k = (j - i) * width;
    forest.get(i + k) == Some(&true) && forest.get(j + k) == Some(&true)
}

#[allow(dead_code)]
pub fn exo3gold(lines: Vec<&str>) -> u32 {
    let mut count: u32 = 0;

    let mut forest = Vec::new();
    let mut width = 0;
    let mut height: usize = 0;
    for line in lines {
        if width == 0 {
            width = line.len()
        }
        for c in line.chars() {
            let is_tree = c == '#';
            forest.push(is_tree);
        }
        height += 1;
    }

    for (i, t) in forest.iter().enumerate() {
        if !t {
            continue;
        }
        let dist_to_right_border = (width - 1 - i % width + width) % width;
        if dist_to_right_border == 0 {
            continue;
        }
        for k in i + 1..=(i + dist_to_right_border) {
            for h in 0..height {
                let j = k + h * width;
                if forest.get(j) == Some(&true) && check_square_gold(i, j, h, &forest, width) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn check_square_gold(i: usize, j: usize, h: usize, forest: &Vec<bool>, width: usize) -> bool {
    let dy = (j - i) % width * width;
    i % width >= h && forest.get(i + dy - h) == Some(&true) && forest.get(j + dy - h) == Some(&true)
}

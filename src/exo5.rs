use std::collections::HashSet;
use std::{ffi::IntoStringError, hash::Hash};

#[allow(dead_code)]
pub fn exo5(lines: Vec<&str>) -> u32 {
    let input = lines.get(0).unwrap();
    let buttons: Vec<&str> = input
        .split(|c| c == '[' || c == ']' || c == ' ')
        .filter(|s| !s.is_empty())
        .collect();
    // println!("{:?}", buttons);
    let mut reachable: HashSet<u32> = HashSet::new();
    reachable.insert(0);
    for _ in 0..3 {
        let new_reachable = next_push(&buttons, &reachable);
        reachable.extend(new_reachable);
    }
    // println!("{:?}", reachable);
    reachable.into_iter().sum()
}

#[allow(dead_code)]
pub fn exo5gold(lines: Vec<&str>) -> u32 {
    let input = lines.get(0).unwrap();
    let buttons: Vec<&str> = input
        .split(|c| c == '[' || c == ']' || c == ' ')
        .filter(|s| !s.is_empty())
        .collect();
    // println!("{:?}", buttons);
    let mut reachable: HashSet<u32> = HashSet::new();
    reachable.insert(0);
    loop {
        let new_reachable = next_push_gold(&buttons, &reachable);
        let previous_n_reachables = reachable.len();
        reachable.extend(new_reachable);
        if reachable.len() == previous_n_reachables {
            break;
        }
    }
    println!("{:?}", reachable);
    reachable.into_iter().sum()
}

fn next_push_gold(buttons: &Vec<&str>, reachable: &HashSet<u32>) -> HashSet<u32> {
    let mut new_reachable = HashSet::new();
    for b in buttons {
        let insertees = match b {
            x if let Ok(n) = x.parse::<u32>() => append(n, reachable),
            x if let Some(rest) = x.strip_prefix('*') => {
                multiply(rest.parse::<u32>().unwrap(), reachable)
            }
            x if let Some(rest) = x.strip_prefix('/') => {
                divide(rest.parse::<u32>().unwrap(), reachable)
            }
            &"bksp" => remove(reachable),
            &"oct" => octify(reachable),
            _ => {
                let mut c = b.chars();
                replace(c.next().unwrap(), c.nth(2).unwrap(), reachable)
            }
        };
        for insertee in insertees {
            if insertee < 10000 {
                new_reachable.insert(insertee);
            }
        }
    }
    new_reachable
}

fn next_push(buttons: &Vec<&str>, reachable: &HashSet<u32>) -> HashSet<u32> {
    let mut new_reachable = HashSet::new();
    for b in buttons {
        let insertees = match b {
            x if let Ok(n) = x.parse::<u32>() => append(n, reachable),
            x if let Some(rest) = x.strip_prefix('*') => {
                multiply(rest.parse::<u32>().unwrap(), reachable)
            }
            x if let Some(rest) = x.strip_prefix('/') => {
                divide(rest.parse::<u32>().unwrap(), reachable)
            }
            &"bksp" => remove(reachable),
            &"oct" => octify(reachable),
            _ => {
                let mut c = b.chars();
                replace(c.next().unwrap(), c.nth(2).unwrap(), reachable)
            }
        };
        for insertee in insertees {
            new_reachable.insert(insertee);
        }
    }
    new_reachable
}

fn append(n: u32, reachables: &HashSet<u32>) -> HashSet<u32> {
    let mut res = HashSet::new();
    for r in reachables {
        let insertee = if *r == 0 { n } else { 10 * r + n };
        res.insert(insertee);
    }
    res
}

fn multiply(n: u32, reachables: &HashSet<u32>) -> HashSet<u32> {
    let mut res = HashSet::new();
    for r in reachables {
        let insertee = n * r;
        res.insert(insertee);
    }
    res
}

fn divide(n: u32, reachables: &HashSet<u32>) -> HashSet<u32> {
    let mut res = HashSet::new();
    for r in reachables {
        let insertee = r / n;
        res.insert(insertee);
    }
    res
}

fn remove(reachables: &HashSet<u32>) -> HashSet<u32> {
    let mut res = HashSet::new();
    for r in reachables {
        let insertee = r / 10;
        res.insert(insertee);
    }
    res
}

fn octify(reachables: &HashSet<u32>) -> HashSet<u32> {
    let mut res = HashSet::new();
    for r in reachables {
        let insertee = to_octal(*r);
        res.insert(insertee);
    }
    res
}

fn to_octal(mut n: u32) -> u32 {
    let mut res = 0;
    let mut pow = 0;
    while n != 0 {
        res += n % 8 * 10u32.pow(pow);
        pow += 1;
        n /= 8;
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn octal_test() {
        assert_eq!(to_octal(123), 173);
        assert_eq!(to_octal(173), 255);
    }
}

fn replace(a: char, b: char, reachables: &HashSet<u32>) -> HashSet<u32> {
    let mut res = HashSet::new();
    for r in reachables {
        let insertee: u32 = r
            .to_string()
            .chars()
            .map(|c| if c == a { b } else { c })
            .collect::<String>()
            .parse()
            .unwrap();
        res.insert(insertee);
    }
    res
}

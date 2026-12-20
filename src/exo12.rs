use std::collections::HashMap;

enum State{
    New,
    Reading_Recursive,
    Reading_Mundane
}

#[allow(dead_code)]
pub fn exo12(lines: Vec<&str>) -> i64 {

    let mut plans = HashMap::new();
    let mut width = 0;
    let mut current_recursive_map = Vec::new();
    let mut current_mundane_map = Vec::new();
    let mut state = State::New;
    let mut current_name = "";
    for line in lines {
        if line.is_empty() {continue}
        if let Some(name) =  line.split('"').nth(1) {
            if current_name != "" {
                plans.insert(String::from(name), (current_recursive_map.clone(), current_mundane_map.clone()));
            }
            current_recursive_map.clear();
            current_mundane_map.clear();
            current_name = name;
            state = State::New;
            continue;
        }
        if width == 0 && let State::Reading_Recursive = state {
            width = line.len()
        }

        for c in line.chars() {
            if let State::New = state {
                state = State::Reading_Recursive;
            } else if c == '#' && let State::Reading_Recursive = state {
                state = State::Reading_Mundane;
            }
            let cu8 = c as u8;
            if let State::Reading_Recursive = state {
                current_recursive_map.push(cu8);
            } else if let State::Reading_Mundane = state {
                current_mundane_map.push(cu8);
            }
        }
    }
    0
}

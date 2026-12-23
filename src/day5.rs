pub fn solve(input: &str) -> (String, String) {
    (task_one(input).to_string(), task_two(input).to_string())
}

fn task_one(input: &str) -> i32 {
    let buttons: Vec<&str> = input.split_whitespace().collect();

    let mut combinations: Vec<Vec<&str>> = Vec::new();
    for i in 0..buttons.len() {
        combinations.push(vec![buttons[i]]);
        for j in 0..buttons.len() {
            combinations.push(vec![buttons[i], buttons[j]]);
            for k in 0..buttons.len() {
                combinations.push(vec![buttons[i], buttons[j], buttons[k]]);
            }
        }
    }

    let mut results: std::collections::HashSet<i32> = std::collections::HashSet::new();
    for c in combinations {
        let mut display = 0;
        for button in c {
            display = button_press(display, button)
        }

        results.insert(display);
    }

    results.iter().sum()
}

fn button_press(display: i32, button: &str) -> i32 {
    match button {
        b if b.len() == 3 => {
            let digit = &b[1..2];
            format!("{display}{digit}").parse().unwrap()
        }
        b if b.starts_with("[*") => {
            let digit: i32 = b[2..3].parse().unwrap();
            digit * display
        }
        b if b.starts_with("[/") => {
            let digit: i32 = b[2..3].parse().unwrap();
            display / digit
        }
        b if b.contains("->") => {
            let old = &b[1..2];
            let new = &b[4..5];
            display.to_string().replace(old, new).parse().unwrap()
        }
        "[oct]" => format!("{:o}", display).parse().unwrap(),
        "[bksp]" => display / 10,
        _ => panic!("I DONT KNOW THIS BUTTON"),
    }
}

fn task_two(input: &str) -> i32 {
    let buttons: Vec<&str> = input.split_whitespace().collect();

    let mut discovered: std::collections::HashSet<i32> = std::collections::HashSet::new();
    discovered.insert(0);
    let mut tree_leaves: Vec<i32> = vec![0];
    while let Some(leaf) = tree_leaves.pop() {
        for button in &buttons {
            let new_leaf = button_press(leaf, button);

            if new_leaf < 10_000 && discovered.insert(new_leaf) {
                tree_leaves.push(new_leaf);
            }
        }
    }

    discovered.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const T1_E1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    #[test]
    fn task1_e1() {
        assert_eq!(task_one(T1_E1), 4268);
    }

    #[test]
    fn task2_e1() {
        assert_eq!(task_two(T1_E1), 35332647);
    }
}

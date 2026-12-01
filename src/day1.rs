pub fn solve(input: &str) -> (String, String) {
    (task_one(input).to_string(), task_two(input).to_string())
}

fn task_one(input: &str) -> i64 {
    let mut counts: std::collections::HashMap<i64, u32> = std::collections::HashMap::new();

    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap())
        .for_each(|n| *counts.entry(n).or_insert(0) += 1);

    let mut sorted: Vec<(i64, u32)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(n, count)| (std::cmp::Reverse(count), n));

    sorted.iter().take(3).map(|&(n, _)| n).product()
}

fn task_two(input: &str) -> i64 {
    let mut counts: std::collections::HashMap<i64, u32> = std::collections::HashMap::new();

    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap())
        .for_each(|n| *counts.entry(n).or_insert(0) += 1);

    let mut sorted: Vec<(i64, u32)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(n, count)| (count, n));

    sorted.iter().take(3).map(|&(n, _)| n).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn task1_example() {
        assert_eq!(task_one(EXAMPLE), 186276);
    }

    #[test]
    fn task2_example() {
        assert_eq!(task_two(EXAMPLE), 193050);
    }
}

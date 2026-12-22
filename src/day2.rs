pub fn solve(input: &str) -> (String, String) {
    (task_one(input).to_string(), task_two(input).to_string())
}

const COLORS: &str = "roygbv";

fn task_one(input: &str) -> u32 {
    let mut distance = 0;
    let mut position = 0;

    input
        .chars()
        .map(|c| COLORS.find(c).unwrap() as u32)
        .for_each(|index| {
            let local_distance = (5 + index - position) % 6 + 1;
            distance += local_distance;
            position = index;
        });

    distance
}

fn task_two(input: &str) -> usize {
    let distance = input.len() * 6;
    let walk_next_loss = input
        .chars()
        .map(|c| "rvbgyo".find(c).unwrap())
        .max()
        .unwrap();

    distance - walk_next_loss
}

#[cfg(test)]
mod tests {
    use super::*;

    const TASK1_EXAMPLE_ONE: &str = "roygbv";
    const TASK1_EXAMPLE_TWO: &str = "vbgyor";
    const TASK1_EXAMPLE_THREE: &str = "vvvvvv";

    #[test]
    fn task1_example_one() {
        assert_eq!(task_one(TASK1_EXAMPLE_ONE), 11);
    }

    #[test]
    fn task1_example_two() {
        assert_eq!(task_one(TASK1_EXAMPLE_TWO), 30);
    }

    #[test]
    fn task1_example_three() {
        assert_eq!(task_one(TASK1_EXAMPLE_THREE), 35);
    }

    const TASK2_EXAMPLE_ONE: &str = "vrvbvg";
    const TASK2_EXAMPLE_TWO: &str = "groovyyoyo";
    const TASK2_EXAMPLE_THREE: &str = "roygbvroygbvroygbv";

    #[test]
    fn task2_example_one() {
        assert_eq!(task_two(TASK2_EXAMPLE_ONE), 33);
    }

    #[test]
    fn task2_example_two() {
        assert_eq!(task_two(TASK2_EXAMPLE_TWO), 55);
    }

    #[test]
    fn task2_example_three() {
        assert_eq!(task_two(TASK2_EXAMPLE_THREE), 103);
    }
}

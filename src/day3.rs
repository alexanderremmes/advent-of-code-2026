pub fn solve(input: &str) -> (String, String) {
    (task_one(input).to_string(), task_two(input).to_string())
}

fn task_one(input: &str) -> u32 {
    let map: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let side_len = map.len();

    let mut n_squares = 0;
    for x in 0..side_len {
        for y in 0..side_len {
            if map[x][y] != b'#' {
                continue;
            }

            let x_to_end = side_len - 1 - x;
            let y_to_end = side_len - 1 - y;
            let max_square_distance = x_to_end.min(y_to_end);
            for i in 1..=max_square_distance {
                if map[x + i][y] == b'#' && map[x][y + i] == b'#' && map[x + i][y + i] == b'#' {
                    n_squares += 1;
                }
            }
        }
    }

    n_squares
}

fn task_two(input: &str) -> usize {
    let map: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let side_len = map.len();

    let mut n_squares = 0;
    for x in 0..side_len {
        for y in 0..side_len {
            if map[x][y] != b'#' {
                continue;
            }

            let max_manhattan_distance = side_len - y - 1;
            for x_distance in 1..side_len - x {
                for y_distance in 0..=x {
                    if x_distance + y_distance > max_manhattan_distance {
                        break;
                    }

                    let (x2, y2) = (x + x_distance, y + y_distance);
                    let (x3, y3) = (x2 - y_distance, y2 + x_distance);
                    let (x4, y4) = (x3 - x_distance, y3 - y_distance);
                    if map[x2][y2] == b'#' && map[x3][y3] == b'#' && map[x4][y4] == b'#' {
                        n_squares += 1;
                    }
                }
            }
        }
    }

    n_squares
}

#[cfg(test)]
mod tests {
    use super::*;

    const T1_E1: &str = "#...#
.....
.....
.....
#...#";
    #[test]
    fn task1_e1() {
        assert_eq!(task_one(T1_E1), 1);
    }

    const T1_E2: &str = ".#..#
.....
.....
.#..#
.....";
    #[test]
    fn task1_e2() {
        assert_eq!(task_one(T1_E2), 1);
    }

    const T1_E3: &str = ".....
.....
.##..
.##..
.....";
    #[test]
    fn task1_e3() {
        assert_eq!(task_one(T1_E3), 1);
    }

    const T1_E4: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    #[test]
    fn task1_e4() {
        assert_eq!(task_one(T1_E4), 1);
    }

    const T1_E5: &str = "#..#
.##.
.##.
#..#";
    #[test]
    fn task1_e5() {
        assert_eq!(task_one(T1_E5), 2);
    }

    const T1_E6: &str = "#...#
.....
..#.#
.....
#.#.#";
    #[test]
    fn task1_e6() {
        assert_eq!(task_one(T1_E6), 2);
    }

    const T1_E7: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    #[test]
    fn task1_e7() {
        assert_eq!(task_one(T1_E7), 2);
    }

    const T1_E8: &str = ".##..
.##.#
.....
#.##.
..##.";
    #[test]
    fn task1_e8() {
        assert_eq!(task_one(T1_E8), 2);
    }

    const T1_E9: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    #[test]
    fn task1_e9() {
        assert_eq!(task_one(T1_E9), 5);
    }

    const T1_E10: &str = "#####
#####
#####
#####
#####";
    #[test]
    fn task1_e10() {
        assert_eq!(task_one(T1_E10), 30);
    }

    const T2_E1: &str = "#...#
.....
.....
.....
#...#";
    #[test]
    fn task2_e1() {
        assert_eq!(task_two(T2_E1), 1);
    }

    const T2_E2: &str = ".#...
....#
.....
#....
...#.";
    #[test]
    fn task2_e2() {
        assert_eq!(task_two(T2_E2), 1);
    }

    const T2_E3: &str = "..#..
.....
#...#
.....
..#..";
    #[test]
    fn task2_e3() {
        assert_eq!(task_two(T2_E3), 1);
    }

    const T2_E4: &str = "....#..
.......
#......
.......
......#
.......
..#....";
    #[test]
    fn task2_e4() {
        assert_eq!(task_two(T2_E4), 1);
    }

    const T2_E5: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    #[test]
    fn task2_e5() {
        assert_eq!(task_two(T2_E5), 6);
    }

    const T2_E6: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
    #[test]
    fn task2_e6() {
        assert_eq!(task_two(T2_E6), 6);
    }

    const T2_E7: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    #[test]
    fn task2_e7() {
        assert_eq!(task_two(T2_E7), 5);
    }

    const T2_E8: &str = "#######
#######
#######
#######
#######
#######
#######";
    #[test]
    fn task2_e8() {
        assert_eq!(task_two(T2_E8), 196);
    }
}

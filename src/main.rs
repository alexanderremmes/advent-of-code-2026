mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
// mod day6;
// mod day7;
// mod day8;
// mod day9;
// mod day10;
// mod day11;
// mod day12;

fn main() {
    let day = std::env::args().nth(1).unwrap_or_else(|| "1".into());
    let path = format!("inputs/day{day}.txt");
    let input = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("Can't read {path}: {e}"));
    let input = input.trim_end();

    let (result_task1, result_task2): (String, String) = match day.as_str() {
        "1" => day1::solve(input),
        "2" => day2::solve(input),
        "3" => day3::solve(input),
        "4" => day4::solve(input),
        "5" => day5::solve(input),
        // "6" =>
        // "7" =>
        // "8" =>
        // "9" =>
        // "10" =>
        // "11" =>
        // "12" =>
        _ => {
            eprintln!("I don't know this day");
            return;
        }
    };

    println!("Task 1: {result_task1}");
    println!("Task 2: {result_task2}");
}

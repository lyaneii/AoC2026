fn run_day(day: u16) -> (u64, u64) {
    let _example_input = aoc2026::input::get(day, "example").unwrap();
    let _real_input = aoc2026::input::get(day, "input").unwrap();

    match day {
        1 => aoc2026::day1::solve(_real_input),
        2 => aoc2026::day2::solve(_real_input),
        _ => return (0, 0),
    }
}

fn main() {
    let result = run_day(2);
    println!(
        "part1: {}\npart2: {}",
        result.0.to_string(),
        result.1.to_string()
    );
}

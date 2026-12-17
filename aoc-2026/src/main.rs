use std::time::Instant;

mod common;
mod days {
    pub mod day01;
    pub mod day02;
    pub mod day03;
    pub mod day04;
    pub mod day05;
    pub mod day06;
    pub mod day07;
    pub mod day08;
    pub mod day09;
    pub mod day10;
    pub mod day11;
    pub mod day12;
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let days = match args.get(1).and_then(|s| s.parse::<u32>().ok()) {
        Some(d) => vec![d],
        None => (1..=12).collect(),
    };

    let use_example = args
        .get(2)
        .is_some_and(|s| s == "example");

    let start = Instant::now();
    let all_days = days.len() > 1;

    for day in days {
        let day_start = Instant::now();
        match day {
            1 => days::day01::run(use_example),
            2 => days::day02::run(use_example),
            3 => days::day03::run(use_example),
            4 => days::day04::run(use_example),
            5 => days::day05::run(use_example),
            6 => days::day06::run(use_example),
            7 => days::day07::run(use_example),
            8 => days::day08::run(use_example),
            9 => days::day09::run(use_example),
            10 => days::day10::run(use_example),
            11 => days::day11::run(use_example),
            12 => days::day12::run(use_example),
            _ => panic!("Day {} not implemented", day),
        }
        println!("Runtime: {:?}\r\n", day_start.elapsed());
    }

    if all_days {
        println!("Total Runtime: {:?}", start.elapsed());
    }
}

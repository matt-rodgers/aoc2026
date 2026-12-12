use std::time::{Duration, Instant};

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;

/// Advent of code 2026 runner
#[derive(argh::FromArgs)]
struct Args {
    /// the day to run, runs all days if omitted
    #[argh(option)]
    day: Option<usize>,
}

fn main() {
    let days: [&dyn Aoc; 12] = [
        &day01::Day01,
        &day02::Day02,
        &day03::Day03,
        &day04::Day04,
        &day05::Day05,
        &day06::Day06,
        &day07::Day07,
        &day08::Day08,
        &day09::Day09,
        &day10::Day10,
        &day11::Day11,
        &day12::Day12,
    ];

    let args: Args = argh::from_env();

    match args.day {
        None => {
            let total_elapsed: Duration = days
                .into_iter()
                .enumerate()
                .map(|(i, aoc)| {
                    let timed = run_with_timing(aoc);
                    println!("day {:2}: {timed}", i + 1);
                    timed.elapsed
                })
                .sum();
            println!("total elapsed time: {} us", total_elapsed.as_micros());
        }
        Some(day) => {
            let aoc = days.get(day - 1).expect("invalid day");
            let timed = run_with_timing(*aoc);
            println!("{timed}");
        }
    }
}

trait Aoc {
    /// Run the problem, returning the part1 and part2 answers as Strings
    fn run(&self) -> (String, String);
}

struct TimedSolution {
    elapsed: Duration,
    pt1: String,
    pt2: String,
}

impl std::fmt::Display for TimedSolution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "pt1 = {:20} pt2 = {:20} elapsed = {} us",
            self.pt1,
            self.pt2,
            self.elapsed.as_micros()
        )
    }
}

fn run_with_timing(aoc: &dyn Aoc) -> TimedSolution {
    let start = Instant::now();
    let (pt1, pt2) = aoc.run();
    let elapsed = Instant::now() - start;

    TimedSolution { elapsed, pt1, pt2 }
}

use std::fs;
use strum::Display;

pub mod day1;
mod day2;

fn main() {
    let day = Day::Day2;

    let result = day.process(SAMPLE);
    println!("Result {day} sample: {result}");

    let result = day.process(INPUT);
    println!("Result 2 {day}: {result}");

    let result = day.process2(SAMPLE);
    println!("Result 2 {day} sample: {result}");

    let result = day.process2(INPUT);
    println!("Result 2 {day}: {result}");
}

const SAMPLE: &str = "sample.txt";
const INPUT: &str = "input.txt";

#[derive(Copy, Clone, Display)]
pub(crate) enum Day {
    Day1 = 1,
    Day2 = 2,
}

impl Day {
    pub(crate) fn process(&self, file: &str) -> i32 {
        let mut lines = self.read_lines(file);
        match self {
            Day::Day1 => day1::Day1::process(&mut lines, |_| {}),
            Day::Day2 => day2::Day2::process(&lines[0], |s| s.chars().collect()),
        }
    }

    pub(crate) fn process2(&self, file: &str) -> i32 {
        let mut lines = self.read_lines(file);
        match self {
            Day::Day1 => day1::Day1::process(&mut lines, |v| v.reverse()),
            Day::Day2 => day2::Day2::process(&lines[0], |v| day2::Day2::transform(v)),
        }
    }

    fn read_lines(&self, name: &str) -> Vec<String> {
        let index = *self as usize;
        let path = format!("data/d{index}/{name}");
        fs::read_to_string(&path)
            .expect(&format!("Can't read {path}"))
            .lines()
            .map(String::from)
            .collect()
    }
}

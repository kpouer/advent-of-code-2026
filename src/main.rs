use std::fs;
use strum::Display;

pub mod day1;

fn main() {
    println!("Hello, world!");
    let day = Day::Day1;
    println!("{day} sample");
    let result = day.process(SAMPLE);
    println!("Result: {result}");
    println!("{day} input");
    let result = day.process(INPUT);
    println!("Result: {result}");
    println!("{day} input");
    let result = day.process2(INPUT);
    println!("Result 2: {result}");
}

const SAMPLE: &str = "sample.txt";
const INPUT: &str = "input.txt";

#[derive(Copy, Clone, Display)]
pub(crate) enum Day {
    Day1 = 1,
}

impl Day {
    pub(crate) fn process(&self, file: &str) -> i32 {
        let mut lines = self.read_lines(file);
        match self {
            Day::Day1 => day1::Day1::process(&mut lines, |_| {}),
        }
    }

    pub(crate) fn process2(&self, file: &str) -> i32 {
        let mut lines = self.read_lines(file);
        match self {
            Day::Day1 => day1::Day1::process(&mut lines, |v| v.reverse()),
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

use std::collections::HashMap;

pub(crate) struct Day1;

impl Day1 {
    pub(crate) fn process(lines: &mut Vec<String>) -> i32 {
        let mut result = Self::build_result(lines);
        result.reverse();
        result[..3]
            .iter()
            .for_each(|line| println!("{} {}", line.0, line.1));
        result[..3]
            .into_iter()
            .map(|(k, _)| k.parse::<i32>().unwrap())
            .fold(1, |acc, v| acc * v)
    }

    pub(crate) fn process2(lines: &mut Vec<String>) -> i32 {
        let mut result = Self::build_result(lines);
        result[..3]
            .iter()
            .for_each(|line| println!("{} {}", line.0, line.1));
        result[..3]
            .into_iter()
            .map(|(k, _)| k.parse::<i32>().unwrap())
            .fold(1, |acc, v| acc * v)
    }

    fn build_result(lines: &mut Vec<String>) -> Vec<(&String, i32)> {
        let mut map = HashMap::new();
        lines.iter().for_each(|line| {
            *map.entry(line).or_insert(0) += 1;
        });

        let mut result = map.into_iter().collect::<Vec<_>>();
        result.sort_by(|(_, l), (_, r)| l.cmp(r));
        result
    }
}

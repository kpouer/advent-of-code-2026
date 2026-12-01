use std::collections::HashMap;

pub(crate) struct Day1;

impl Day1 {
    pub(crate) fn process(lines: &mut Vec<String>, func: fn(&mut Vec<i32>)) -> i32 {
        let mut result = Self::build_result(lines);
        func(&mut result);
        result.reverse();
        result[..3].into_iter().fold(1, |acc, v| acc * v)
    }

    fn build_result(lines: &mut Vec<String>) -> Vec<(i32)> {
        let mut map = HashMap::new();
        lines.iter().for_each(|line| {
            *map.entry(line).or_insert(0) += 1;
        });

        let mut result = map.into_iter().collect::<Vec<_>>();
        result.sort_by(|(_, l), (_, r)| l.cmp(r));
        result
            .into_iter()
            .map(|(k, _)| k.parse::<i32>().unwrap())
            .collect()
    }
}

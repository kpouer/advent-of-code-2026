use std::collections::HashMap;
use std::sync::LazyLock;

pub(crate) struct Day2;

const WAYPOINT: LazyLock<Vec<char>> = LazyLock::new(|| "roygbv".chars().collect());
const WEIGHT_MAP: LazyLock<HashMap<char, usize>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    map.insert('r', 0);
    map.insert('v', 1);
    map.insert('b', 2);
    map.insert('g', 3);
    map.insert('y', 4);
    map.insert('o', 5);
    map
});

struct Travel {
    pos: usize,
    walked: usize,
}

impl Travel {
    fn walk(&mut self, c: char) {
        loop {
            let current = WAYPOINT[self.pos];
            self.pos = (self.pos + 1) % WAYPOINT.len();
            self.walked += 1;
            if c == current {
                break;
            }
        }
    }
}

impl Day2 {
    pub(crate) fn process(program: &str, func: fn(&str) -> Vec<char>) -> i32 {
        let program = func(program);
        let mut travel = Travel { pos: 1, walked: 0 };
        for c in program {
            travel.walk(c);
        }
        travel.walked as i32
    }

    pub(crate) fn transform(program: &str) -> Vec<char> {
        let mut chars = program.chars().collect::<Vec<char>>();
        chars.sort_by(|a, b| WEIGHT_MAP[a].cmp(&WEIGHT_MAP[b]));
        chars
    }
}

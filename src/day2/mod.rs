use std::sync::LazyLock;

pub(crate) struct Day2;

const WAYPOINT: LazyLock<Vec<char>> = LazyLock::new(|| "roygbv".chars().collect());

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
    pub(crate) fn process(lines: &mut Vec<String>, func: fn(&mut Vec<i32>)) -> i32 {
        Self::process_program(&lines[0], func)
    }

    pub(crate) fn process_program(program: &str, func: fn(&mut Vec<i32>)) -> i32 {
        let mut travel = Travel { pos: 1, walked: 0 };
        for c in program.chars() {
            travel.walk(c);
        }
        travel.walked as i32
    }
}

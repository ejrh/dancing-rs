use std::fmt;
use std::fmt::{Display, Formatter};

pub trait Instrument {
    fn enter_search(&mut self) {}
    fn exit_search(&mut self) {}
    fn count_solution(&mut self) {}
}

impl Instrument for () {}

#[derive(Debug, Default)]
pub struct Instrumenter {
    level: usize,
    num_searches: usize,
    searches_by_level: Vec<usize>,
    num_solutions: usize,
}

impl Instrument for Instrumenter {
    fn enter_search(&mut self) {
        self.num_searches += 1;
        if self.searches_by_level.len() <= self.level {
            self.searches_by_level.push(0);
        }
        self.searches_by_level[self.level] += 1;
        self.level += 1;
    }

    fn exit_search(&mut self) {
        self.level -= 1;
    }

    fn count_solution(&mut self) {
        self.num_solutions += 1;
    }
}

impl Display for Instrumenter {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "num searches: {}; by level:", self.num_searches)?;
        for (level, searches) in self.searches_by_level.iter().enumerate() {
            writeln!(f, "{} = {}", level, searches)?;
        }
        writeln!(f, "num solutions: {}", self.num_solutions)?;
        Ok(())
    }
}

use std::fmt;
use std::fmt::{Display, Formatter};

pub trait Instrument {
    fn enter_search(&mut self, level: usize) {}
    fn exit_search(&mut self) {}
    fn count_solution(&mut self) {}
    fn count_horizontal_mutation(&mut self) {}
    fn count_vertical_mutation(&mut self) {}
}

impl Instrument for () {}

#[derive(Debug, Default)]
pub struct Stats {
    searches: usize,
    horizontal_mutations: usize,
    vertical_mutations: usize,
    solutions: usize,
}

#[derive(Debug, Default)]
pub struct Instrumenter {
    level_stack: Vec<usize>,
    stats_by_level: Vec<Stats>,
}

impl Instrumenter {
    pub fn current_stats(&mut self) -> &mut Stats {
        let level = self.level_stack.last().copied().unwrap_or(0);
        while self.stats_by_level.len() <= level {
            self.stats_by_level.push(Stats::default());
        }
        let stats = &mut self.stats_by_level[level];
        stats
    }

    pub fn total_stats(&self) -> Stats {
        let mut total = Stats::default();
        for stats in &self.stats_by_level {
            total.searches += stats.searches;
            total.horizontal_mutations += stats.horizontal_mutations;
            total.vertical_mutations += stats.vertical_mutations;
            total.solutions += stats.solutions;
        }
        total
    }
}

impl Instrument for Instrumenter {
    fn enter_search(&mut self, level: usize) {
        self.level_stack.push(level);
        let stats = self.current_stats();
        stats.searches += 1;
    }

    fn exit_search(&mut self) {
        self.level_stack.pop();
    }

    fn count_solution(&mut self) {
        let stats = self.current_stats();
        stats.solutions += 1;
    }

    fn count_horizontal_mutation(&mut self) {
        let stats = self.current_stats();
        stats.horizontal_mutations += 1;
    }

    fn count_vertical_mutation(&mut self) {
        let stats = self.current_stats();
        stats.vertical_mutations += 1;
    }
}

impl Display for Instrumenter {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "     Level  Searches    H Muts    V Muts     Solns")?;
        for (level, stats) in self.stats_by_level.iter().enumerate() {
            writeln!(f, " {:>9} {:>9} {:>9} {:>9} {:>9}",
                     level, stats.searches, stats.horizontal_mutations, stats.vertical_mutations, stats.solutions)?;
        }
        let stats = self.total_stats();
        writeln!(f, "     TOTAL {:>9} {:>9} {:>9} {:>9}",
                 stats.searches, stats.horizontal_mutations, stats.vertical_mutations, stats.solutions)?;
        Ok(())
    }
}

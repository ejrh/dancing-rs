use std::time::Instant;

use dancing_rust::{Matrix, search, Index, Instrumenter};
use dancing_rust::puzzles::kakuro::*;

fn main() {
    let mut k = parse_kakuro(BIG_KAKURO_TEXT);
    let mut m = make_kakuro_puzzle(&k);

    println!("Matrix size: headers {}, nodes {}", m.headers.len(), m.nodes.len());

    let start_time = Instant::now();
    let mut num_solutions = 0;
    let mut solution_callback = |rows: &[Index], m: &Matrix| {
        println!("Solution rows: {:?}", rows);
        decipher_solution(m, rows, &mut k);
        println!("Solution:\n{}", k);
        num_solutions += 1;
    };
    let mut instrumenter = Instrumenter::default();
    search(&mut m, &mut solution_callback, &mut instrumenter);
    let stop_time = Instant::now();
    println!("Search took {:?}", stop_time - start_time);

    print!("{}", instrumenter);

    println!("Found {} solutions", num_solutions);
}

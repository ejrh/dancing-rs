use std::time::Instant;

use dancing_rust::{Matrix, search, Index, Instrumenter, compress, optimise};
use dancing_rust::puzzles::pentominoes::*;

fn main() {
    let mut m = make_pentominoes_puzzle();

    println!("Matrix size: headers {}, nodes {}", m.headers.len(), m.nodes.len());
    optimise(&mut m);
    compress(&mut m);
    println!("Optimised: headers {}, nodes {}", m.headers.len(), m.nodes.len());

    let start_time = Instant::now();
    let mut num_solutions = 0;
    let mut solution_callback = |_rows: &[Index], _m: &Matrix| {
        // println!("Solution rows: {:?}", rows);
        // decipher_solution(m, rows, &mut k);
        // println!("Solution:\n{}", k);
        num_solutions += 1;
    };
    let mut instrumenter = Instrumenter::default();
    search(&mut m, &mut solution_callback, &mut instrumenter);
    let stop_time = Instant::now();
    println!("Search took {:?}", stop_time - start_time);

    print!("{}", instrumenter);

    println!("Found {} solutions", num_solutions);
}

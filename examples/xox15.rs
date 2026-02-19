use std::time::Instant;

use dancing_rust::{Matrix, search, Index};
use dancing_rust::puzzles::kakuro::*;

// The part of the problem describable as a Kakuro puzzle
// (We explicitly add a couple of extra constraints after parsing this)
pub const XOX15_KAKURO_TEXT: &str = r"
      X,15\,15\,15\
    \15,  _,  _,  _
    \15,  _,  _,  _
    \15,  _,  _,  _
";

fn main() {
    let mut k = parse_kakuro(XOX15_KAKURO_TEXT);

    // Extra constraints for diagonals
    let pt = PartitionTable::new();
    k.add_block(&[(1, 1), (2, 2), (3, 3)], &pt.partitions_for(15, 3));
    k.add_block(&[(1, 3), (2, 2), (3, 1)], &pt.partitions_for(15, 3));

    // An extra constraint for the whole thing, but we don't actually need this and it runs a lot faster without it!
    // k.add_block(&[(1, 1), (1, 2), (1, 3), (2, 1), (2, 2), (2, 3), (3, 1), (3, 2), (3, 3)],
    //             &pt.partitions_for(45, 9));

    let mut m = make_kakuro_puzzle(&k);

    let start_time = Instant::now();
    let mut num_solutions = 0;
    let mut solution_callback = |rows: &[Index], m: &Matrix| {
        decipher_solution(m, rows, &mut k);
        println!("Solution:\n{}", k);
        num_solutions += 1;
    };
    let mut instrumenter = ();
    search(&mut m, &mut solution_callback, &mut instrumenter);
    let stop_time = Instant::now();
    println!("Search took {:?}", stop_time - start_time);

    println!("Found {} solutions", num_solutions);
}

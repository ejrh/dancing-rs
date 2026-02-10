use std::time::Instant;

use dancing_rust::{Index, Instrumenter, Matrix, search};

fn make_puzzle(size: usize) -> Matrix {
    let mut m = Matrix::new();

    let dsize = 2 * size - 1;

    let mut r_cols = vec!();
    let mut f_cols = vec!();
    let mut a_cols = vec!();
    let mut b_cols = vec!();

    for i in 0..size {
        r_cols.push(m.add_column(format!("R{}", i), true));
    }
    for i in 0..size {
        f_cols.push(m.add_column(format!("F{}", i), true));
    }
    for i in 0..dsize {
        a_cols.push(m.add_column(format!("A{}", i), false));
    }
    for i in 0..dsize {
        b_cols.push(m.add_column(format!("B{}", i), false));
    }

    for (i, &r_col) in r_cols.iter().enumerate() {
        for (j, &f_col) in f_cols.iter().enumerate() {
            let a = i + j;
            let b = size - 1 - i + j;
            let a_col = a_cols[a];
            let b_col = b_cols[b];
            m.add_row(&[r_col, f_col, a_col, b_col]);
        }
    }

    m
}

pub fn main() {
    let mut m = make_puzzle(8);

    //println!("Matrix:\n{}", m);
    println!("Matrix size: headers {}, nodes {}", m.headers.len(), m.nodes.len());

    let start_time = Instant::now();
    let mut num_solutions = 0;
    let mut solution_callback = |rows: &[Index], _: &Matrix| {
        println!("Solution rows: {:?}", rows);
        num_solutions += 1;
    };
    let mut instrumenter = Instrumenter::default();
    search(&mut m, &mut solution_callback, &mut instrumenter);
    let stop_time = Instant::now();
    println!("Search took {:?}", stop_time - start_time);

    print!("{}", instrumenter);

    println!("Found {} solutions", num_solutions);
}

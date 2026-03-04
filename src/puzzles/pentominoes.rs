use std::collections::HashMap;

use crate::{Index, Matrix};

const PENTOMINO_LENGTH: usize = 5;

struct Pentomino {
    name: &'static str,
    pos: [(isize, isize); PENTOMINO_LENGTH],
    flips: usize,
    rotations: usize,
    rows: isize,
    cols: isize,
}

impl Pentomino {
    const fn new(name: &'static str, pos: [(isize, isize); PENTOMINO_LENGTH], flips: usize, rotations: usize, rows: isize, cols: isize) -> Self {
        Self { name, pos, flips, rotations, rows, cols }
    }

    fn arrange(&self, row: isize, col: isize, rotation: usize, flip: bool) -> [(isize, isize); PENTOMINO_LENGTH] {
        let pos = self.pos
            .map(|(mut r, mut c)| {
                if flip {
                    c = self.cols - 1 - c;
                }

                let mut rows = self.rows;
                let mut cols = self.cols;

                for _ in 0..rotation {
                    (r, c) = (c, rows - 1 - r);
                    (rows, cols) = (cols, rows);
                }

                (r + row, c + col)
            });

        pos
    }
}

const PENTOMINOES: &[Pentomino] = &[
    Pentomino::new("F", [(0,1),(0,2),(1,0),(1,1),(2,1)], 2, 4, 3, 3 ),
    Pentomino::new("I", [(0,0),(1,0),(2,0),(3,0),(4,0)], 1, 2, 5, 1 ),
    Pentomino::new("L", [(0,0),(1,0),(2,0),(3,0),(3,1)], 2, 4, 4, 2 ),
    Pentomino::new("N", [(0,1),(1,1),(2,0),(2,1),(3,0)], 2, 4, 4, 2 ),
    Pentomino::new("P", [(0,0),(0,1),(1,0),(1,1),(2,0)], 2, 4, 3, 2 ),
    Pentomino::new("T", [(0,0),(0,1),(0,2),(1,1),(2,1)], 1, 4, 3, 3 ),
    Pentomino::new("U", [(0,0),(0,2),(1,0),(1,1),(1,2)], 1, 4, 2, 3 ),
    Pentomino::new("V", [(0,0),(1,0),(2,0),(2,1),(2,2)], 1, 4, 3, 3 ),
    Pentomino::new("W", [(0,0),(1,0),(1,1),(2,1),(2,2)], 1, 4, 3, 3 ),
    Pentomino::new("X", [(0,1),(1,0),(1,1),(1,2),(2,1)], 1, 1, 3, 3 ),
    Pentomino::new("Y", [(0,1),(1,0),(1,1),(2,1),(3,1)], 2, 4, 4, 2 ),
    Pentomino::new("Z", [(0,0),(0,1),(1,1),(2,1),(2,2)], 2, 2, 3, 3 ),
];

const BOARD_SIZE: isize = 8;

pub fn make_pentominoes_puzzle() -> Matrix {
    let mut m = Matrix::new();

    let square_cols = (0..BOARD_SIZE)
        .flat_map(|i| (0..BOARD_SIZE).map(move |j| (i, j)))
        .filter(|&(i, j)| !(3..=4).contains(&i) || !(3..=4).contains(&j))
        .map(|(i, j)| {
            let col = m.add_column(format!("X_{}_{}", i, j), true);
            ((i, j), col)
        })
        .collect::<HashMap<(isize, isize), Index>>();

    let piece_cols = PENTOMINOES.iter()
        .map(|p| m.add_column(format!("P_{}", p.name), true)).collect::<Vec<Index>>();

    for (p, piece) in PENTOMINOES.iter().enumerate() {
        let piece_col = piece_cols[p];

        for flip in 0..piece.flips {
            for rotation in 0..piece.rotations {
                for i in 0..BOARD_SIZE {
                    for j in 0..BOARD_SIZE {
                        let pos = piece.arrange(i, j, rotation, [false, true][flip]);

                        let square_cols = pos.map(|(r, c)| square_cols.get(&(r, c)).cloned().unwrap_or(0));

                        if square_cols.iter().any(|&c| c == 0) {
                            continue;
                        }

                        let mut cols = Vec::from(square_cols);
                        cols.push(piece_col);

                        let id = m.add_row(&cols);
                        // println!("{} - {:?}", id.unwrap(), cols.iter().map(|ix| &m.headers[*ix].name).collect::<Vec<_>>());
                    }
                }
            }
        }
    }

    m
}

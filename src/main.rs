use std::fmt;
use std::time::Instant;

type Index = u16;

struct Header {
    name: String,
    primary: bool,
    size: usize,
}

struct Node {
    up: Index,
    down: Index,
    left: Index,
    right: Index,
    column: Index,
}

struct Matrix {
    headers: Vec::<Header>,
    nodes: Vec::<Node>,
    num_solutions: usize
}

fn is_header_for(col_idx: &Index, m: &Matrix) -> bool {
    if (*col_idx as usize) < 1 { return false; }
    if (*col_idx as usize) > m.headers.len() { return false; }
    true
}

macro_rules! foreachlink {
    (@ $m:expr; Skip $field:ident; $varname:ident = $start:expr; $blk: block) => {
        let mut $varname: Index = $start;
        loop {
            $varname = $m.nodes[usize::from($varname)].$field;
            if $varname == $start {
                break;
            }
            $blk;
        };
    };
    (@ $m:expr; All $field:ident; $varname:ident = $start:expr; $blk: block) => {
        let mut $varname: Index = $start;
        loop {
            $blk;
            $varname = $m.nodes[usize::from($varname)].$field;
            if $varname == $start {
                break;
            }
        };
    };

    ($m:expr; $mode:ident Up; $varname:ident = $start:expr; $blk: block) => {
        foreachlink!(@ $m; $mode up; $varname = $start; $blk)
    };
    ($m:expr; $mode:ident Down; $varname:ident = $start:expr; $blk: block) => {
        foreachlink!(@ $m; $mode down; $varname = $start; $blk)
    };
    ($m:expr; $mode:ident Left; $varname:ident = $start:expr; $blk: block) => {
        foreachlink!(@ $m; $mode left; $varname = $start; $blk)
    };
    ($m:expr; $mode:ident Right; $varname:ident = $start:expr; $blk: block) => {
        foreachlink!(@ $m; $mode right; $varname = $start; $blk)
    };
}

enum MatrixIterationDirection {
    Up,
    Down,
    Left,
    Right,
}

struct MatrixIterator<'a> {
    matrix: &'a Matrix,
    current_idx: Index,
    end_idx: Index,
    finished: bool,
    direction: MatrixIterationDirection,
}

impl Iterator for MatrixIterator<'_> {
    type Item = Index;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }

        let idx = self.current_idx;
        let ref node = self.matrix.nodes[self.current_idx as usize];
        self.current_idx = match &self.direction {
            MatrixIterationDirection::Up => node.up,
            MatrixIterationDirection::Down => node.down,
            MatrixIterationDirection::Left => node.left,
            MatrixIterationDirection::Right => node.right
        };

        if self.current_idx == self.end_idx {
            self.finished = true;
        }

        Some(idx)
    }
}

impl Matrix {
    pub fn new() -> Self {
        Matrix {
            headers: vec![
                Header { name: String::from("ROOT"), primary: false, size: 0 }
            ],
            nodes: vec![
                Node { up: 0, down: 0, left: 0, right: 0, column: 0 }
            ],
            num_solutions: 0,
        }
    }

    pub fn up_from(&self, start_idx: Index) -> MatrixIterator {
        MatrixIterator { matrix: &self, current_idx: start_idx, end_idx: start_idx, finished: false, direction: MatrixIterationDirection::Up }
    }

    pub fn down_from(&self, start_idx: Index) -> MatrixIterator {
        MatrixIterator { matrix: &self, current_idx: start_idx, end_idx: start_idx, finished: false, direction: MatrixIterationDirection::Down }
    }

    pub fn left_from(&self, start_idx: Index) -> MatrixIterator {
        MatrixIterator { matrix: &self, current_idx: start_idx, end_idx: start_idx, finished: false, direction: MatrixIterationDirection::Left }
    }

    pub fn right_from(&self, start_idx: Index) -> MatrixIterator {
        MatrixIterator { matrix: &self, current_idx: start_idx, end_idx: start_idx, finished: false, direction: MatrixIterationDirection::Right }
    }

    fn insert_before(&mut self, idx: Index, before_idx: Index) {
        let after_idx = self.nodes[usize::from(before_idx)].left;
        self.nodes[usize::from(before_idx)].left = idx;
        self.nodes[usize::from(after_idx)].right = idx;
        self.nodes[usize::from(idx)].left = after_idx;
        self.nodes[usize::from(idx)].right = before_idx;
    }

    fn insert_after(&mut self, idx: Index, after_idx: Index) {
        let before_idx = self.nodes[usize::from(after_idx)].right;
        self.nodes[usize::from(before_idx)].left = idx;
        self.nodes[usize::from(after_idx)].right = idx;
        self.nodes[usize::from(idx)].left = after_idx;
        self.nodes[usize::from(idx)].right = before_idx;
    }

    fn insert_above(&mut self, idx: Index, above_idx: Index) {
        let below_idx = self.nodes[usize::from(above_idx)].up;
        self.nodes[usize::from(above_idx)].up = idx;
        self.nodes[usize::from(below_idx)].down = idx;
        self.nodes[usize::from(idx)].up = below_idx;
        self.nodes[usize::from(idx)].down = above_idx;
    }

    fn create_node(&mut self) -> Index {
        let idx: Index = Index::try_from(self.nodes.len()).expect("Node overflow!");
        self.nodes.push(Node { up: idx, down: idx, left: idx, right: idx, column: idx });
        idx
    }

    fn add_column(&mut self, name: String, primary: bool) -> Index {
        assert_eq!(self.nodes.len(), self.headers.len());
        let idx = self.create_node();
        self.insert_before(idx, 0);
        self.headers.push(Header { name, primary, size: 0 });
        idx
    }

    fn add_row(&mut self, cols: &[Index]) -> Index {
        let mut last_idx = 0;
        for col_idx in cols {
            assert!(is_header_for(col_idx, self));
            self.headers[*col_idx as usize].size += 1;
            let new_idx = self.create_node();
            self.nodes[new_idx as usize].column = *col_idx;
            self.insert_above(new_idx, *col_idx);
            if last_idx != 0 {
                self.insert_after(new_idx, last_idx);
            }
            last_idx = new_idx;
        }
        last_idx
    }

    fn remove_horizontally(&mut self, idx: Index) -> () {
        let left_idx: Index = self.nodes[idx as usize].left;
        let right_idx: Index = self.nodes[idx as usize].right;
        self.nodes[left_idx as usize].right = right_idx;
        self.nodes[right_idx as usize].left = left_idx;
    }

    fn restore_horizontally(&mut self, idx: Index) -> () {
        let left_idx: Index = self.nodes[idx as usize].left;
        let right_idx: Index = self.nodes[idx as usize].right;
        self.nodes[left_idx as usize].right = idx;
        self.nodes[right_idx as usize].left = idx;
    }

    fn remove_vertically(&mut self, idx: Index) -> () {
        let up_idx: Index = self.nodes[idx as usize].up;
        let down_idx: Index = self.nodes[idx as usize].down;
        self.nodes[up_idx as usize].down = down_idx;
        self.nodes[down_idx as usize].up = up_idx;
    }

    fn restore_vertically(&mut self, idx: Index) -> () {
        let up_idx: Index = self.nodes[idx as usize].up;
        let down_idx: Index = self.nodes[idx as usize].down;
        self.nodes[up_idx as usize].down = idx;
        self.nodes[down_idx as usize].up = idx;
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut cols = vec!(0; self.headers.len());
        let mut col: usize = 0;

        for col_idx in self.right_from(0) {
            let ref h = self.headers[usize::from(col_idx)];
            if !h.primary {
                write!(f, "?")?;
            } else {
                write!(f, " ")?;
            }
            write!(f, "{:<7}", h.name)?;
            cols[col_idx as usize] = col;
            col += 1;
        }
        write!(f, "\n")?;

        for col_idx in self.right_from(0) {
            for row_idx in self.down_from(col_idx).skip(1) {
                if row_idx == col_idx { continue; } // skip the header row

                let mut current_col = 0;

                let ncol1 = cols[self.nodes[row_idx as usize].column as usize];
                let ncol0 = cols[self.nodes[self.nodes[row_idx as usize].left as usize].column as usize];
                if ncol0 < ncol1 { continue; } // start of row is to the left, so already done this one

                for idx in self.right_from(row_idx) {
                    let ref n = self.nodes[idx as usize];
                    let ncol = cols[n.column as usize];
                    while current_col < ncol {
                        write!(f, " {:<7}", " ")?;
                        current_col = current_col + 1;
                    }
                    write!(f, " {:<7}", idx)?;
                    current_col = current_col + 1;
                }
                write!(f, "\n")?;
            }
        }

        Ok(())
    }
}

fn choose_column(m: &Matrix) -> Option<Index> {
    let first_col_idx = m.nodes[0].right;
    if first_col_idx == 0 {
        return None;
    }

    for col_idx in m.right_from(0) {
        if !m.headers[col_idx as usize].primary {
            continue;
        }
        assert!(is_header_for(&col_idx, m));
        return Some(col_idx);
    }

    None
}

fn cover_column(m: &mut Matrix, col_idx: Index) -> () {
    assert!(is_header_for(&col_idx, m));
    m.remove_horizontally(col_idx);
    foreachlink!(m; Skip Down; row_idx = col_idx; {
        foreachlink!(m; Skip Right; idx = row_idx; {
            m.remove_vertically(idx);
            m.headers[m.nodes[idx as usize].column as usize].size -= 1;
        });
    });
}

fn uncover_column(m: &mut Matrix, col_idx: Index) -> () {
    assert!(is_header_for(&col_idx, m));
    foreachlink!(m; Skip Up; row_idx = col_idx; {
        foreachlink!(m; Skip Left; idx = row_idx; {
            m.restore_vertically(idx);
            m.headers[m.nodes[idx as usize].column as usize].size += 1;
        });
    });
    m.restore_horizontally(col_idx);
}

fn search(m: &mut Matrix, solution: &mut Vec<Index>) -> () {
    let maybe_col_idx = choose_column(m);
    if maybe_col_idx.is_none() {
        //println!("Found solution: {:?}", solution);
        m.num_solutions += 1;
        return;
    }
    let col_idx = maybe_col_idx.unwrap();
    //println!("Chose column: {}", col_idx);

    cover_column(m, col_idx);

    //println!("Matrix:\n{}", m);

    foreachlink!(m; Skip Down; row_idx = col_idx; {
        solution.push(row_idx);
        foreachlink!(m; Skip Right; idx = row_idx; {
            cover_column(m, m.nodes[idx as usize].column);
        });

        search(m, solution);

        foreachlink!(m; Skip Right; idx = row_idx; {
            uncover_column(m, m.nodes[idx as usize].column);
        });
        solution.pop();
    });

    uncover_column(m, col_idx);
}

fn make_queens_puzzle(size: usize) -> Matrix {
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

    for i in 0..size {
        for j in 0..size {
            let a = i + j;
            let b = size - 1 - i + j;
            let r_col = r_cols[i];
            let f_col = f_cols[j];
            let a_col = a_cols[a];
            let b_col = b_cols[b];
            m.add_row(&[r_col, f_col, a_col, b_col]);
        }
    }

    m
}

pub fn main() {
    let mut m = make_queens_puzzle(8);

    //println!("Matrix:\n{}", m);
    println!("Matrix size: headers {}, nodes {}", m.headers.len(), m.nodes.len());

    let start_time = Instant::now();
    let mut solution = vec![];
    search(&mut m, &mut solution);
    let stop_time = Instant::now();
    println!("Search took {:?}", stop_time - start_time);

    println!("Found {} solutions", m.num_solutions);
}

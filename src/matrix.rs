use std::collections::HashSet;
use std::fmt;

pub type Index = u16;

#[derive(Debug)]
pub struct IndexedVec<T>(pub(crate) Vec<T>);

impl<T> IndexedVec<T> {
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.iter()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn push(&mut self, value: T) {
        self.0.push(value)
    }
}

impl<T> From<Vec<T>> for IndexedVec<T> {
    fn from(value: Vec<T>) -> Self {
        Self(value)
    }
}

impl<T> std::ops::Index<Index> for IndexedVec<T> {
    type Output = T;

    fn index(&self, index: Index) -> &Self::Output {
        // UNSAFE: only safe to index the matrix using valid `Index`es that are valid in it!
        unsafe { self.0.get_unchecked(index as usize) }
    }
}

impl<T> std::ops::IndexMut<Index> for IndexedVec<T> {
    fn index_mut(&mut self, index: Index) -> &mut Self::Output {
        // UNSAFE: only safe to index the matrix using valid `Index`es that are valid in it!
        unsafe { self.0.get_unchecked_mut(index as usize) }
    }
}

impl<T> IntoIterator for IndexedVec<T> {
    type Item = <Vec<T> as IntoIterator>::Item;
    type IntoIter = <Vec<T> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

#[derive(Debug)]
pub struct Header {
    pub name: String,
    pub(crate) primary: bool,
    pub(crate) size: u32,
    pub(crate) covered: bool,
}

pub struct Node {
    pub(crate) up: Index,
    pub(crate) down: Index,
    pub(crate) left: Index,
    pub(crate) right: Index,
    pub(crate) column: Index,
}

pub struct Matrix {
    pub headers: IndexedVec<Header>,
    pub nodes: IndexedVec<Node>,
    pub num_rows: usize,
}

#[macro_export]
macro_rules! foreachlink {
    (@ $m:expr; Skip $field:ident; $varname:ident = $start:expr; $blk: block) => {
        let mut $varname: Index = $start;
        loop {
            $varname = $m.nodes[$varname].$field;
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
            $varname = $m.nodes[$varname].$field;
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

pub enum MatrixIterationDirection {
    Up,
    Down,
    Left,
    Right,
}

pub struct MatrixIterator<'a> {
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
        let node = &self.matrix.nodes[self.current_idx];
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

pub struct AllRowsIterator<'a> {
    matrix: &'a Matrix,
    column_iterator: MatrixIterator<'a>,
    row_iterator: MatrixIterator<'a>,
    current_col: Index,
    columns_done: HashSet<Index>,
}

impl<'a> AllRowsIterator<'a> {
    fn new(matrix: &'a Matrix) -> Self {
        let mut row_iterator = matrix.down_from(0);
        row_iterator.finished = true;
        Self {
            matrix,
            column_iterator: matrix.right_from(0),
            row_iterator,
            current_col: 0,
            columns_done: HashSet::new(),
        }
    }
}

impl Iterator for AllRowsIterator<'_> {
    type Item = Index;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(row) = self.row_iterator.next() {
                // Check if any node in the row was in an already-done column
                if self.matrix.right_from(row).any(|node| self.columns_done.contains(&self.matrix.nodes[node].column)) {
                    continue;
                }
                return Some(row);
            }

            // The column was exhausted; mark it done and start the next one
            self.columns_done.insert(self.current_col);

            let col = self.column_iterator.next()?;

            self.current_col = col;
            self.row_iterator = self.matrix.down_from(col);
            self.row_iterator.next();
        }
    }
}

impl Default for Matrix {
    fn default() -> Self {
        Self::new()
    }
}

impl Matrix {
    pub fn new() -> Self {
        Matrix {
            headers: vec![
                Header { name: String::from("ROOT"), primary: false, size: 0, covered: false }
            ].into(),
            nodes: vec![
                Node { up: 0, down: 0, left: 0, right: 0, column: 0 }
            ].into(),
            num_rows: 0,
        }
    }

    pub fn up_from(&self, start_idx: Index) -> MatrixIterator<'_> {
        MatrixIterator { matrix: self, current_idx: start_idx, end_idx: start_idx, finished: false, direction: MatrixIterationDirection::Up }
    }

    pub fn down_from(&self, start_idx: Index) -> MatrixIterator<'_> {
        MatrixIterator { matrix: self, current_idx: start_idx, end_idx: start_idx, finished: false, direction: MatrixIterationDirection::Down }
    }

    pub fn left_from(&self, start_idx: Index) -> MatrixIterator<'_> {
        MatrixIterator { matrix: self, current_idx: start_idx, end_idx: start_idx, finished: false, direction: MatrixIterationDirection::Left }
    }

    pub fn right_from(&self, start_idx: Index) -> MatrixIterator<'_> {
        MatrixIterator { matrix: self, current_idx: start_idx, end_idx: start_idx, finished: false, direction: MatrixIterationDirection::Right }
    }

    fn insert_before(&mut self, idx: Index, before_idx: Index) {
        let after_idx = self.nodes[before_idx].left;
        self.nodes[before_idx].left = idx;
        self.nodes[after_idx].right = idx;
        self.nodes[idx].left = after_idx;
        self.nodes[idx].right = before_idx;
    }

    fn insert_after(&mut self, idx: Index, after_idx: Index) {
        let before_idx = self.nodes[after_idx].right;
        self.nodes[before_idx].left = idx;
        self.nodes[after_idx].right = idx;
        self.nodes[idx].left = after_idx;
        self.nodes[idx].right = before_idx;
    }

    fn insert_above(&mut self, idx: Index, above_idx: Index) {
        let below_idx = self.nodes[above_idx].up;
        self.nodes[above_idx].up = idx;
        self.nodes[below_idx].down = idx;
        self.nodes[idx].up = below_idx;
        self.nodes[idx].down = above_idx;
    }

    fn create_node(&mut self) -> Index {
        let idx: Index = Index::try_from(self.nodes.len()).expect("Node overflow!");
        self.nodes.push(Node { up: idx, down: idx, left: idx, right: idx, column: idx });
        idx
    }

    pub fn add_column(&mut self, name: String, primary: bool) -> Index {
        assert_eq!(self.nodes.len(), self.headers.len());
        let idx = self.create_node();
        self.insert_before(idx, 0);
        self.headers.push(Header { name, primary, size: 0, covered: false });
        idx
    }

    pub fn add_row(&mut self, cols: &[Index]) -> Option<Index> {
        let mut left_most: Option<(Index, Index)> = None;
        let mut last_idx = 0;
        for col_idx in cols {
            assert!(self.is_header(col_idx));
            self.headers[*col_idx].size += 1;
            let new_idx = self.create_node();
            self.nodes[new_idx].column = *col_idx;
            self.insert_above(new_idx, *col_idx);
            if last_idx != 0 {
                self.insert_after(new_idx, last_idx);
            }
            last_idx = new_idx;

            // Keep track of the canonical row id (i.e. that of the node in the left-most column
            // included in the row, regardless of column order)
            if left_most.is_none() || *col_idx < left_most.unwrap().0 {
                left_most = Some((*col_idx, new_idx));
            }
        }
        self.num_rows += 1;
        left_most.map(|lm| lm.1)
    }

    pub(crate) fn remove_horizontally(&mut self, idx: Index) {
        let left_idx: Index = self.nodes[idx].left;
        let right_idx: Index = self.nodes[idx].right;
        self.nodes[left_idx].right = right_idx;
        self.nodes[right_idx].left = left_idx;
    }

    pub(crate) fn restore_horizontally(&mut self, idx: Index) {
        let left_idx: Index = self.nodes[idx].left;
        let right_idx: Index = self.nodes[idx].right;
        self.nodes[left_idx].right = idx;
        self.nodes[right_idx].left = idx;
    }

    pub(crate) fn remove_vertically(&mut self, idx: Index) {
        let up_idx: Index = self.nodes[idx].up;
        let down_idx: Index = self.nodes[idx].down;
        self.nodes[up_idx].down = down_idx;
        self.nodes[down_idx].up = up_idx;
    }

    pub(crate) fn restore_vertically(&mut self, idx: Index) {
        let up_idx: Index = self.nodes[idx].up;
        let down_idx: Index = self.nodes[idx].down;
        self.nodes[up_idx].down = idx;
        self.nodes[down_idx].up = idx;
    }

    pub fn is_header(&self, col_idx: &Index) -> bool {
        if (*col_idx as usize) < 1 { return false; }
        if (*col_idx as usize) > self.headers.len() { return false; }
        true
    }

    pub fn column_headers(&self, idx: Index) -> impl Iterator<Item=&Header> {
        self.right_from(idx).map(|idx| &self.headers[self.nodes[idx].column])
    }

    pub fn all_rows(&'_ self) -> AllRowsIterator<'_> {
        AllRowsIterator::new(self)
    }

    pub fn canonical_row(&self, idx: Index) -> Index {
        let canonical_row_idx = self.right_from(idx).min().unwrap_or(idx);
        canonical_row_idx
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut cols: IndexedVec<usize> = vec!(0; self.headers.len()).into();

        for (col, col_idx) in self.right_from(0).enumerate() {
            let h = &self.headers[col_idx];
            let n = if !h.primary {
                format!("?{}", h.name)
            } else {
                h.name.clone()
            };
            write!(f, "{:>8}", n)?;
            cols[col_idx] = col;
        }
        writeln!(f)?;

        for row_idx in self.all_rows() {
            let mut current_col = 0;

            for idx in self.right_from(row_idx) {
                let n = &self.nodes[idx];
                let ncol = cols[n.column];
                while current_col < ncol {
                    write!(f, "{:>8}", " ")?;
                    current_col += 1;
                }
                write!(f, "{:>8}", idx)?;
                current_col += 1;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_matrix_display() {
        let mut m = Matrix::new();
        let a = m.add_column("A".to_owned(), true);
        let b = m.add_column("B".to_owned(), false);
        m.add_row(&[a]);
        m.add_row(&[a, b]);
        m.add_row(&[b]);

        let text = format!("{}", m);
        println!("{}", text);
        assert_eq!("   ?ROOT       A      ?B
               3
               4       5
                       6\n", text);
    }

    #[test]
    fn test_all_rows() {
        const NUM_COLS: usize = 4;
        const NUM_ROWS: usize = 1 << NUM_COLS;
        let mut m = Matrix::new();
        let col_idxs = (0..NUM_COLS)
            .map(|i| m.add_column(format!("C_{i}"), true))
            .collect::<Vec<_>>();

        let row_idxs = (0..NUM_ROWS)
            .filter_map(|i| {
                let mut cols = Vec::new();
                for j in col_idxs.iter().enumerate() {
                    if i & (1 << j.0) != 0 {
                        cols.push(*j.1);
                    }
                }
                m.add_row(&cols)
            })
            .collect::<HashSet<_>>();

        let all_rows = m.all_rows().collect::<HashSet<_>>();

        assert_eq!(row_idxs, all_rows);
    }
}

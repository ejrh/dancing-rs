use std::collections::HashSet;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

use crate::{Matrix, Index};

/* From Knuth TAOCP vol 4b, p 180 (7.2.2.1, problem 430) */
pub const KAKURO_TEXT: &str = r"
      X,6\,10\,  X
     \5, _,  _,14\
    \19, _,  _,  _
      X,\6,  _,  _
";

/* From Knuth TAOCP vol 4b, p 181 (7.2.2.1, problem 431) */
pub const BIG_KAKURO_TEXT: &str = r"
      X, 6\,  13\, 19\, 27\,    X,  41\,  18\,   7\,    X,32\,  10\,13\,21\
    \27,  _,    _,   _,   _,   \8,    _,    _,    _,  \29,  _,    _,  _,  _
    \11,  _,    _,   _,   _,17\13,    _,    _,    _,26\16,  _,    _,  _,  _
    \41,  _,    _,   _,   _,    _,    _,    _,15\18,    _,  _,    _,  _,  _
      X,32\,15\38,   _,   _,    _,    _,    _,    _,    _,  _,  10\,17\,32\
    \22,  _,    _,   _,   _,    _,    _,10\23,    _,    _,  _,    _,  _,  _
    \10,  _,    _,  7\,41\7,    _,    _,    _,42\29,    _,  _,    _,  _,  _
    \18,  _,    _,   _,   _, 14\7,    _,    _,    _,28\28,  _,    _,  _,  _
    \26,  _,    _,   _,   _,    _,11\14,    _,    _,    _,15\,32\16,  _,  _
    \23,  _,    _,   _,   _,    _,    _,24\22,    _,    _,  _,    _,  _,  _
      X,12\,  15\,9\37,   _,    _,    _,    _,    _,    _,  _,    _,13\,16\
    \24,  _,    _,   _,   _,    _, 6\41,    _,    _,    _,  _,    _,  _,  _
    \14,  _,    _,   _,   _,  \22,    _,    _,    _,  \14,  _,    _,  _,  _
    \30,  _,    _,   _,   _,   \9,    _,    _,    _,  \29,  _,    _,  _,  _
";

pub fn make_kakuro_puzzle(kakuro: &Kakuro) -> Matrix {
    let mut m = Matrix::new();

    let mut block_headers = vec![0; kakuro.blocks.len()];
    let mut digit_headers = vec![vec![0; PartitionTable::MAX_DIGIT + 1]; kakuro.blocks.len()];
    let mut cell_headers = vec![vec![0; kakuro.size.1]; kakuro.size.0];

    let mut rows_to_make = Vec::new();

    for (bn, block) in kakuro.blocks.iter().enumerate() {
        block_headers[bn] = m.add_column(format!("B_{bn}"), true);

        let digits = block.partitions.iter().fold(0, std::ops::BitOr::bitor);
        for digit in PartitionTable::digits(digits) {
            digit_headers[bn][digit] = m.add_column(format!("D_{bn}_{digit}"), false);
        }

        for partition in &block.partitions {
            let mut headers = vec![block_headers[bn]];

            for digit in PartitionTable::digits(digits) {
                if partition & PartitionTable::encode(&[digit]) == 0 {
                    headers.push(digit_headers[bn][digit]);
                }
            }

            rows_to_make.push(headers);
        }
    }

    for (r, row) in cell_headers.iter_mut().enumerate() {
        for (c, cell_header) in row.iter_mut().enumerate() {
            let block_nums = &kakuro.cell_blocks[r][c];
            if block_nums.is_empty() {
                continue;
            }

            *cell_header = m.add_column(format!("X_{r}_{c}"), true);

            let common_digits = block_nums.iter()
                .map(|bn| kakuro.blocks[*bn].partitions.iter().fold(0, std::ops::BitOr::bitor))
                .fold(PartitionTable::ALL_DIGITS, std::ops::BitAnd::bitand);

            for digit in PartitionTable::digits(common_digits) {
                let mut headers = vec![*cell_header];
                for bn in block_nums {
                    headers.push(digit_headers[*bn][digit]);
                }

                rows_to_make.push(headers);
            }
        }
    }

    for r in rows_to_make {
        m.add_row(&r);
    }

    m
}

fn make_cell_blocks((r, c): (usize, usize), blocks: &[Block]) -> Vec<Vec<HashSet<usize>>> {
    let mut cell_blocks = vec![vec![HashSet::new(); c]; r];

    for (bn, b) in blocks.iter().enumerate() {
        for (r, c) in &b.cells {
            cell_blocks[*r][*c].insert(bn);
        }
    }

    cell_blocks
}

pub fn parse_kakuro(text: &str) -> Kakuro {
    struct BlockConstruction {
        current: Vec<LinearBlock>,
        complete: Vec<LinearBlock>,
    }

    impl BlockConstruction {
        fn new() -> BlockConstruction {
            BlockConstruction { current: Vec::new(), complete: Vec::new() }
        }

        fn start_block(&mut self, sum: usize, pos: (usize, usize), dir: BlockDir) {
            let b = LinearBlock { pos, dir, sum, count: 0 };
            self.current.push(b);
        }

        fn continue_blocks(&mut self, (r, c): (usize, usize)) {
            for b in self.current.iter_mut() {
                if (b.dir == BlockDir::Across && b.pos == (r, c - b.count))
                        || (b.dir == BlockDir::Down && b.pos == (r - b.count, c)) {
                    b.count += 1;
                }
            }
        }

        fn stop_blocks(&mut self, (r, c): (usize, usize)) {
            for b in std::mem::take(&mut self.current) {
                if (b.dir == BlockDir::Across && (c == 0 || b.pos.0 == r)) || (b.dir == BlockDir::Down && b.pos.1 == c) {
                    self.complete.push(b);
                } else {
                    self.current.push(b);
                }
            }
        }

        fn finish(mut self) -> Vec<LinearBlock> {
            self.complete.append(&mut self.current);
            self.complete
        }
    }

    let mut cells = Vec::new();
    let mut blocks = BlockConstruction::new();

    let mut r = 0;
    let mut max_c = 0;
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }

        let mut c = 0;
        cells.push(Vec::new());

        for part in line.split(',') {
            let Ok(cell) = part.trim().try_into()
            else {
                panic!("Can't parse {part} as cell");
            };

            if let Cell::Empty = cell {
                blocks.continue_blocks((r, c));
            } else {
                blocks.stop_blocks((r, c));
            }
            match cell {
                Cell::Empty | Cell::Known(_) => {},
                Cell::Filled => {},
                Cell::Clue(across, down) => {
                    if across > 0 {
                        blocks.start_block(across, (r, c + 1), BlockDir::Across);
                    }
                    if down > 0 {
                        blocks.start_block(down, (r + 1, c), BlockDir::Down);
                    }
                },
            }
            cells[r].push(cell);
            c += 1;
            max_c = max_c.max(c);
        }
        r += 1;
    }

    fn convert_to_block(lb: LinearBlock, pt: &PartitionTable) -> Block {
        let cells = match lb.dir {
            BlockDir::Across => (0..lb.count).map(|i| (lb.pos.0, lb.pos.1 + i)).collect(),
            BlockDir::Down => (0..lb.count).map(|i| (lb.pos.0 + i, lb.pos.1)).collect(),
        };

        Block {
            cells,
            partitions: pt.partitions_for(lb.sum, lb.count),
        }
    }

    let size = (r, max_c);
    let pt = PartitionTable::new();
    let blocks = blocks.finish().into_iter().map(
        |lb| convert_to_block(lb, &pt)
    ).collect::<Vec<_>>();
    let cell_blocks = make_cell_blocks(size, &blocks);
    Kakuro { size, cells, blocks, cell_blocks }
}

#[derive(Debug, PartialEq)]
struct LinearBlock {
    pos: (usize, usize),
    dir: BlockDir,
    sum: usize,
    count: usize,
}

#[derive(Debug, PartialEq)]
enum Cell {
    Empty,
    Known(usize),
    Filled,
    Clue(usize, usize),
}

impl TryFrom<&str> for Cell {
    type Error = &'static str;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        if text == "_" {
            return Ok(Cell::Empty)
        }
        else if text == "X" {
            return Ok(Cell::Filled);
        }

        let spl = text.split(r"\").collect::<Vec<_>>();
        if spl.len() == 2 {
            let across = usize::from_str(spl[1]).unwrap_or(0);
            let down = usize::from_str(spl[0]).unwrap_or(0);
            if across == 0 && down == 0 {
                return Err("Must have across or down count");
            }
            return Ok(Cell::Clue(across, down))
        }

        Err("Not a clue")
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            Cell::Empty => write!(f, "_")?,
            Cell::Known(digit) => write!(f, "{}", digit)?,
            Cell::Filled => write!(f, "X")?,
            Cell::Clue(0, down) => write!(f, "{}\\", down)?,
            Cell::Clue(across, 0) => write!(f, "\\{}", across)?,
            Cell::Clue(across, down) => write!(f, "{}\\{}", across, down)?,
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
enum BlockDir {
    Across,
    Down,
}

#[derive(Debug, PartialEq)]
struct Block {
    cells: HashSet<(usize, usize)>,
    partitions: Vec<usize>,
}

pub struct Kakuro {
    size: (usize, usize),
    cells: Vec<Vec<Cell>>,
    blocks: Vec<Block>,
    cell_blocks: Vec<Vec<HashSet<usize>>>,
}

impl Kakuro {
    pub fn add_block(&mut self, cells: &[(usize, usize)], partitions: &[usize]) {
        let block_num = self.blocks.len();

        self.blocks.push(Block {
            cells: cells.iter().cloned().collect(),
            partitions: partitions.to_owned(),
        });

        for (r, c) in cells {
            self.cell_blocks[*r][*c].insert(block_num);
        }
    }
}

impl Kakuro {
    fn set_solution(&mut self, position: (usize, usize), digit: usize) {
        self.cells[position.0][position.1] = Cell::Known(digit);
    }
}

impl Display for Kakuro {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for row in &self.cells {
            for (c, cell) in row.iter().enumerate() {
                write!(f, "{:>5}", cell.to_string())?;
                if c < self.size.1 - 1 {
                    write!(f, ",")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

pub struct PartitionTable {
    indices: Vec<Vec<usize>>,
    table: Vec<usize>,
}

impl PartitionTable {
    const MAX_DIGIT: usize = 9;
    const ALL_DIGITS: usize = (1 << Self::MAX_DIGIT) - 1;
    const SIZE: usize = 1 << Self::MAX_DIGIT;
    const MAX_VALUE: usize = Self::MAX_DIGIT * (Self::MAX_DIGIT + 1) / 2;

    pub fn new() -> PartitionTable {
        let mut table = vec![0; Self::SIZE];
        let mut indices = vec![vec![0; Self::MAX_DIGIT + 1]; Self::MAX_VALUE + 1];

        for (i, item) in table.iter_mut().enumerate().skip(1) {
            let (sum, count) = Self::decode(i);
            *item = indices[sum][count];
            indices[sum][count] = i;
        }

        PartitionTable { indices, table }
    }

    pub fn partitions_for(&self, sum: usize, count: usize) -> Vec<usize> {
        let mut partitions = Vec::new();
        let mut index = self.indices[sum][count];
        while index != 0 {
            partitions.push(index);
            index = self.table[index];
        }
        partitions
    }

    fn encode(digits: &[usize]) -> usize {
        let mut index = 0;
        for digit in digits {
            index += 1 << (digit - 1);
        }
        index
    }

    fn decode(mut index: usize) -> (usize, usize) {
        let mut sum = 0;
        let mut count = 0;
        for pos in 1.. {
            if index & 1 != 0 {
                sum += pos;
                count += 1;
            }

            index >>= 1;
            if index == 0 { break; }
        }
        (sum, count)
    }

    fn digits(mut index: usize) -> Vec<usize> {
        let mut digits = Vec::new();
        for pos in 1.. {
            if index & 1 != 0 {
                digits.push(pos);
            }

            index >>= 1;
            if index == 0 { break; }
        }
        digits
    }
}

pub fn decipher_solution(matrix: &Matrix, solution: &[Index], kakuro: &mut Kakuro) {
    for row in solution {
        let mut pos: Option<(usize, usize)> = None;
        let mut digit: Option<usize> = None;
        for header in matrix.column_headers(*row) {
            if header.name.starts_with("X_") {
                let parts = header.name[2..].split("_").collect::<Vec<_>>();
                let r = parts[0].parse().unwrap();
                let c = parts[1].parse().unwrap();
                pos = Some((r, c));
            } else if header.name.starts_with("D_") {
                let parts = header.name[2..].split("_").collect::<Vec<_>>();
                digit = Some(parts[1].parse().unwrap());
            }
        }

        if let (Some(pos), Some(digit)) = (pos, digit) {
             kakuro.set_solution(pos, digit);
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_make_kakuro_puzzle() {
        let pt = PartitionTable::new();
        let kakuro = Kakuro {
            size: (2, 2),
            cells: vec![
                vec![Cell::Empty, Cell::Empty],
                vec![Cell::Empty, Cell::Empty],
            ],
            blocks: vec![
                Block { cells: [(0, 0), (0, 1)].into(), partitions: pt.partitions_for(11, 2) },
                Block { cells: [(1, 0), (1, 1)].into(), partitions: pt.partitions_for(4, 2) },
                Block { cells: [(0, 0), (1, 0)].into(), partitions: pt.partitions_for(9, 2) },
                Block { cells: [(0, 1), (1, 1)].into(), partitions: pt.partitions_for(6, 2) },
            ],
            cell_blocks: vec![
                vec![[0, 2].into(), [0, 3].into()],
                vec![[1, 2].into(), [1, 3].into()],
            ],
        };
        let m = make_kakuro_puzzle(&kakuro);
        let header_names = m.headers.iter().map(|h| format!("{}/{}", h.name, h.size)).collect::<Vec<_>>();
        assert_eq!(vec!["ROOT/0",
                        "B_0/4", "D_0_2/5", "D_0_3/4", "D_0_4/5", "D_0_5/5", "D_0_6/4", "D_0_7/4", "D_0_8/4", "D_0_9/3",
                        "B_1/1", "D_1_1/2", "D_1_3/1",
                        "B_2/4", "D_2_1/4", "D_2_2/4", "D_2_3/5", "D_2_4/4", "D_2_5/4", "D_2_6/4", "D_2_7/4", "D_2_8/4",
                        "B_3/2", "D_3_1/2", "D_3_2/2", "D_3_4/2", "D_3_5/2",
                        "X_0_0/7", "X_0_1/3", "X_1_0/2", "X_1_1/1"], header_names);
    }

    #[test]
    fn test_parse_cell() {
        assert_eq!(Ok(Cell::Empty), "_".try_into());
        assert_eq!(Ok(Cell::Filled), "X".try_into());
        assert!(Cell::try_from("???").is_err());
        assert_eq!(Ok(Cell::Clue(0, 7)), "7\\".try_into());
        assert_eq!(Ok(Cell::Clue(5, 0)), "\\5".try_into());
        assert_eq!(Ok(Cell::Clue(3, 2)), "2\\3".try_into());
        assert!(Cell::try_from("\\").is_err());
        assert!(Cell::try_from("a\\").is_err());
        assert!(Cell::try_from("1\\2\\3").is_err());
    }

    #[test]
    fn test_parse_kakuro() {
        let kakuro = parse_kakuro(KAKURO_TEXT);

        let pt = PartitionTable::new();

        assert_eq!((4, 4), kakuro.size);
        assert_eq!(vec![Cell::Filled, Cell::Clue(0, 6), Cell::Clue(0, 10), Cell::Filled], kakuro.cells[0]);
        assert_eq!(vec![Cell::Clue(5, 0), Cell::Empty, Cell::Empty, Cell::Clue(0, 14)], kakuro.cells[1]);
        assert_eq!(vec![Cell::Clue(19, 0), Cell::Empty, Cell::Empty, Cell::Empty], kakuro.cells[2]);
        assert_eq!(vec![Cell::Filled, Cell::Clue(6, 0), Cell::Empty, Cell::Empty], kakuro.cells[3]);

        assert_eq!(6, kakuro.blocks.len());
        assert!(kakuro.blocks.contains(&Block { cells: [(1, 1), (1, 2)].into(), partitions: pt.partitions_for(5, 2) }));
        assert!(kakuro.blocks.contains(&Block { cells: [(2, 1), (2, 2), (2, 3)].into(), partitions: pt.partitions_for(19, 3) }));
        assert!(kakuro.blocks.contains(&Block { cells: [(3, 2), (3, 3)].into(), partitions: pt.partitions_for(6, 2) }));
        assert!(kakuro.blocks.contains(&Block { cells: [(1, 1), (2, 1)].into(), partitions: pt.partitions_for(6, 2) }));
        assert!(kakuro.blocks.contains(&Block { cells: [(1, 2), (2, 2), (3, 2)].into(), partitions: pt.partitions_for(10, 3) }));
        assert!(kakuro.blocks.contains(&Block { cells: [(2, 3), (3, 3)].into(), partitions: pt.partitions_for(14, 2) }));
    }

    #[test]
    fn test_encode() {
        assert_eq!(1, PartitionTable::encode(&[1]));
        assert_eq!(16, PartitionTable::encode(&[5]));
        assert_eq!(21, PartitionTable::encode(&[1,3,5]));
    }

    #[test]
    fn test_decode() {
        assert_eq!((1, 1), PartitionTable::decode(1));
        assert_eq!((5, 1), PartitionTable::decode(16));
        assert_eq!((9, 3), PartitionTable::decode(21));
    }

    #[test]
    fn test_partitions() {
        let pt = PartitionTable::new();

        assert_eq!(vec![PartitionTable::encode(&[5])], pt.partitions_for(5, 1));
        assert_eq!(vec![PartitionTable::encode(&[1,2,3,4,5,6,7,8,9])], pt.partitions_for(45, 9));
    }
}

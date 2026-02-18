use std::fmt::{Display, Formatter};
use std::str::FromStr;
use std::time::Instant;

use dancing_rust::{Matrix, search, Index, Instrumenter};

/* From Knuth TAOCP vol 4b, p 180 (7.2.2.1, problem 430) */
const KAKURO_TEXT: &str = r"
      X,6\,10\,  X
     \5, _,  _,14\
    \19, _,  _,  _
      X,\6,  _,  _
";

/* From Knuth TAOCP vol 4b, p 181 (7.2.2.1, problem 431) */
const BIG_KAKURO_TEXT: &str = r"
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

fn make_kakuro_puzzle(kakuro: &Kakuro) -> Matrix {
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
            let (a_block, d_block) = kakuro.cell_blocks[r][c];
            if a_block.is_none() && d_block.is_none() {
                continue;
            }

            *cell_header = m.add_column(format!("X_{r}_{c}"), true);

            let a_digits = a_block.map(|bn| kakuro.blocks[bn].partitions.iter().fold(0, std::ops::BitOr::bitor)).unwrap_or(PartitionTable::ALL_DIGITS);
            let d_digits = d_block.map(|bn| kakuro.blocks[bn].partitions.iter().fold(0, std::ops::BitOr::bitor)).unwrap_or(PartitionTable::ALL_DIGITS);

            let common_digits = a_digits & d_digits;

            for digit in PartitionTable::digits(common_digits) {
                let mut headers = vec![*cell_header];
                if let Some(bn) = a_block { headers.push(digit_headers[bn][digit]); }
                if let Some(bn) = d_block { headers.push(digit_headers[bn][digit]); }

                rows_to_make.push(headers);
            }
        }
    }

    for r in rows_to_make {
        m.add_row(&r);
    }

    m
}

fn make_cell_blocks((r, c): (usize, usize), blocks: &[Block]) -> Vec<Vec<(Option<usize>, Option<usize>)>> {
    let mut cell_blocks = vec![vec![(None, None); c]; r];

    for (bn, b) in blocks.iter().enumerate() {
        match b.dir {
            BlockDir::Across => {
                for i in 0..b.count {
                    let r = b.pos.0;
                    let c = b.pos.1 + i;
                    cell_blocks[r][c].0 = Some(bn);
                }
            }
            BlockDir::Down => {
                for i in 0..b.count {
                    let r = b.pos.0 + i;
                    let c = b.pos.1;
                    cell_blocks[r][c].1 = Some(bn);
                }
            }
        }
    }

    cell_blocks
}

fn parse_kakuro(text: &str) -> Kakuro {
    struct BlockConstruction {
        current: Vec<Block>,
        complete: Vec<Block>,
    }

    impl BlockConstruction {
        fn new() -> BlockConstruction {
            BlockConstruction { current: Vec::new(), complete: Vec::new() }
        }

        fn start_block(&mut self, sum: usize, pos: (usize, usize), dir: BlockDir) {
            let b = Block { pos, dir, sum, count: 0, partitions: Vec::new() };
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

        fn finish(mut self) -> Vec<Block> {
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

    let size = (r, max_c);
    let mut blocks = blocks.finish();
    let pt = PartitionTable::new();
    for b in blocks.iter_mut() {
        b.partitions = pt.partitions_for(b.sum, b.count);
    }
    let cell_blocks = make_cell_blocks(size, &blocks);
    Kakuro { size, cells, blocks, cell_blocks }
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
    pos: (usize, usize),
    dir: BlockDir,
    sum: usize,
    count: usize,
    partitions: Vec<usize>,
}

struct Kakuro {
    size: (usize, usize),
    cells: Vec<Vec<Cell>>,
    blocks: Vec<Block>,
    cell_blocks: Vec<Vec<(Option<usize>, Option<usize>)>>,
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

struct PartitionTable {
    indices: Vec<Vec<usize>>,
    table: Vec<usize>,
}

impl PartitionTable {
    const MAX_DIGIT: usize = 9;
    const ALL_DIGITS: usize = (1 << Self::MAX_DIGIT) - 1;
    const SIZE: usize = 1 << Self::MAX_DIGIT;
    const MAX_VALUE: usize = Self::MAX_DIGIT * (Self::MAX_DIGIT + 1) / 2;

    fn new() -> PartitionTable {
        let mut table = vec![0; Self::SIZE];
        let mut indices = vec![vec![0; Self::MAX_DIGIT + 1]; Self::MAX_VALUE + 1];

        for (i, item) in table.iter_mut().enumerate().skip(1) {
            let (sum, count) = Self::decode(i);
            *item = indices[sum][count];
            indices[sum][count] = i;
        }

        PartitionTable { indices, table }
    }

    fn partitions_for(&self, sum: usize, count: usize) -> Vec<usize> {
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

fn decipher_solution(matrix: &Matrix, solution: &[Index], kakuro: &mut Kakuro) {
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
                Block { pos: (0, 0), dir: BlockDir::Across, sum: 11, count: 2, partitions: pt.partitions_for(11, 2) },
                Block { pos: (1, 0), dir: BlockDir::Across, sum: 4, count: 2, partitions: pt.partitions_for(4, 2) },
                Block { pos: (0, 0), dir: BlockDir::Down, sum: 9, count: 2, partitions: pt.partitions_for(9, 2) },
                Block { pos: (0, 1), dir: BlockDir::Down, sum: 6, count: 2, partitions: pt.partitions_for(6, 2) },
            ],
            cell_blocks: vec![
                vec![(Some(0), Some(2)), (Some(0), Some(3))],
                vec![(Some(1), Some(2)), (Some(1), Some(3))],
            ],
        };
        let mut m = make_kakuro_puzzle(&kakuro);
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
        assert!(kakuro.blocks.contains(&Block { pos: (1, 1), dir: BlockDir::Across, sum: 5, count: 2, partitions: pt.partitions_for(5, 2) }));
        assert!(kakuro.blocks.contains(&Block { pos: (2, 1), dir: BlockDir::Across, sum: 19, count: 3, partitions: pt.partitions_for(19, 3) }));
        assert!(kakuro.blocks.contains(&Block { pos: (3, 2), dir: BlockDir::Across, sum: 6, count: 2, partitions: pt.partitions_for(6, 2) }));
        assert!(kakuro.blocks.contains(&Block { pos: (1, 1), dir: BlockDir::Down, sum: 6, count: 2, partitions: pt.partitions_for(6, 2) }));
        assert!(kakuro.blocks.contains(&Block { pos: (1, 2), dir: BlockDir::Down, sum: 10, count: 3, partitions: pt.partitions_for(10, 3) }));
        assert!(kakuro.blocks.contains(&Block { pos: (2, 3), dir: BlockDir::Down, sum: 14, count: 2, partitions: pt.partitions_for(14, 2) }));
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

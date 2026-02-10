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
            let (a_block, d_block) = kakuro.cells[r][c];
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

fn make_cells((r, c): (usize, usize), blocks: &[Block]) -> Vec<Vec<(Option<usize>, Option<usize>)>> {
    let mut cells = vec![vec![(None, None); c]; r];

    for (bn, b) in blocks.iter().enumerate() {
        match b.dir {
            BlockDir::Across => {
                for i in 0..b.count {
                    let r = b.pos.0;
                    let c = b.pos.1 + i;
                    cells[r][c].0 = Some(bn);
                }
            }
            BlockDir::Down => {
                for i in 0..b.count {
                    let r = b.pos.0 + i;
                    let c = b.pos.1;
                    cells[r][c].1 = Some(bn);
                }
            }
        }
    }

    cells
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

    let mut blocks = BlockConstruction::new();

    let mut r = 0;
    let mut max_c = 0;
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }

        let mut c = 0;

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
                Cell::Empty => {},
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
    let cells = make_cells(size, &blocks);
    Kakuro { size, cells, blocks }
}

#[derive(Debug, PartialEq)]
enum Cell {
    Empty,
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
    cells: Vec<Vec<(Option<usize>, Option<usize>)>>,
    blocks: Vec<Block>,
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

fn main() {
    let k = parse_kakuro(KAKURO_TEXT);
    let mut m = make_kakuro_puzzle(&k);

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

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_make_kakuro_puzzle() {
        let pt = PartitionTable::new();
        let kakuro = Kakuro {
            size: (2, 2),
            cells: vec![
                vec![(Some(0), Some(2)), (Some(0), Some(3))],
                vec![(Some(1), Some(2)), (Some(1), Some(3))],
            ],
            blocks: vec![
                Block { pos: (0, 0), dir: BlockDir::Across, sum: 11, count: 2, partitions: pt.partitions_for(11, 2) },
                Block { pos: (1, 0), dir: BlockDir::Across, sum: 4, count: 2, partitions: pt.partitions_for(4, 2) },
                Block { pos: (0, 0), dir: BlockDir::Down, sum: 9, count: 2, partitions: pt.partitions_for(9, 2) },
                Block { pos: (0, 1), dir: BlockDir::Down, sum: 6, count: 2, partitions: pt.partitions_for(6, 2) },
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

use crate::{foreachlink, Index, Instrument, Matrix};

fn choose_column(m: &Matrix) -> Option<Index> {
    let mut best_size = u32::MAX;
    let mut best_col = None;

    for col_idx in m.right_from(m.nodes[0].right) {
        if !m.headers[col_idx].primary {
            //TODO put all the primary columns at the front and stop when we reach the end of them
            continue;
        }

        if m.headers[col_idx].size < best_size {
            best_col = Some(col_idx);
            best_size = m.headers[col_idx].size;
            if best_size <= 1 {
                break;
            }
        }
    }

    best_col
}

fn cover_column(m: &mut Matrix, col_idx: Index, instrument: &mut impl Instrument) {
    debug_assert!(m.is_header(&col_idx));
    debug_assert!(!m.headers[col_idx].covered);
    m.remove_horizontally(col_idx);
    instrument.count_horizontal_mutation();
    m.headers[col_idx].covered = true;
    foreachlink!(m; Skip Down; row_idx = col_idx; {
        foreachlink!(m; Skip Right; idx = row_idx; {
            m.remove_vertically(idx);
            m.headers[m.nodes[idx].column].size -= 1;
            instrument.count_vertical_mutation();
        });
    });
}

pub(crate) fn uncover_column(m: &mut Matrix, col_idx: Index) {
    debug_assert!(m.is_header(&col_idx));
    debug_assert!(m.headers[col_idx].covered);
    foreachlink!(m; Skip Up; row_idx = col_idx; {
        foreachlink!(m; Skip Left; idx = row_idx; {
            m.restore_vertically(idx);
            m.headers[m.nodes[idx].column].size += 1;
        });
    });
    m.restore_horizontally(col_idx);
    m.headers[col_idx].covered = false;
}

fn search_recursively(m: &mut Matrix, depth: usize, solution_buffer: &mut [Index],
                      solution_callback: &mut impl FnMut(&[Index], &Matrix),
                      instrumenter: &mut impl Instrument) {
    instrumenter.enter_search(depth);

    let Some(col_idx) = choose_column(m)
    else {
        solution_callback(&solution_buffer[..depth], m);
        instrumenter.count_solution();
        instrumenter.exit_search();
        return;
    };
    //println!("Chose {col_idx} {} with size {}", m.headers[col_idx].name, m.headers[col_idx].size);

    if m.nodes[col_idx].down == col_idx {
        instrumenter.exit_search();
        return;
    }

    cover_column(m, col_idx, instrumenter);
    // UNSAFE: caller has provided solution_buffer with space for all possible solutions; we also
    // know the callee will only set subsequent items, though we sever the borrow for convenience
    let solution_slot = unsafe { &mut *(solution_buffer.get_unchecked_mut(depth) as *mut _) };

    foreachlink!(m; Skip Down; row_idx = col_idx; {
        *solution_slot = row_idx;
        foreachlink!(m; Skip Right; idx = row_idx; {
            cover_column(m, m.nodes[idx].column, instrumenter);
        });

        search_recursively(m, depth + 1, solution_buffer, solution_callback, instrumenter);

        foreachlink!(m; Skip Left; idx = row_idx; {
            uncover_column(m, m.nodes[idx].column);
        });
    });

    uncover_column(m, col_idx);

    instrumenter.exit_search();
}

pub fn search(m: &mut Matrix,
              solution_callback: &mut impl FnMut(&[Index], &Matrix),
              instrumenter: &mut impl Instrument,
) {
    let mut solution_buffer = vec![0; m.num_rows];
    search_recursively(m, 0, &mut solution_buffer, solution_callback, instrumenter);
}

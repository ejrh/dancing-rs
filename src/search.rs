use crate::{foreachlink, Index, Instrument, Matrix};

fn choose_column(m: &Matrix) -> Option<Index> {
    let first_col_idx = m.nodes[0].right;
    if first_col_idx == 0 {
        return None;
    }

    for col_idx in m.right_from(0) {
        if !m.headers[col_idx as usize].primary {
            continue;
        }
        assert!(m.is_header(&col_idx));
        return Some(col_idx);
    }

    None
}

fn cover_column(m: &mut Matrix, col_idx: Index) {
    assert!(m.is_header(&col_idx));
    m.remove_horizontally(col_idx);
    foreachlink!(m; Skip Down; row_idx = col_idx; {
        foreachlink!(m; Skip Right; idx = row_idx; {
            m.remove_vertically(idx);
            m.headers[m.nodes[idx as usize].column as usize].size -= 1;
        });
    });
}

fn uncover_column(m: &mut Matrix, col_idx: Index) {
    assert!(m.is_header(&col_idx));
    foreachlink!(m; Skip Up; row_idx = col_idx; {
        foreachlink!(m; Skip Left; idx = row_idx; {
            m.restore_vertically(idx);
            m.headers[m.nodes[idx as usize].column as usize].size += 1;
        });
    });
    m.restore_horizontally(col_idx);
}

fn search_recursively(m: &mut Matrix, solution_buffer: &mut Vec<Index>,
                      solution_callback: &mut impl FnMut(&[Index], &Matrix),
                      instrumenter: &mut impl Instrument) {
    instrumenter.enter_search();

    let maybe_col_idx = choose_column(m);
    if maybe_col_idx.is_none() {
        solution_callback(solution_buffer, m);
        instrumenter.count_solution();
        instrumenter.exit_search();
        return;
    }
    let col_idx = maybe_col_idx.unwrap();

    cover_column(m, col_idx);

    foreachlink!(m; Skip Down; row_idx = col_idx; {
        solution_buffer.push(row_idx);
        foreachlink!(m; Skip Right; idx = row_idx; {
            cover_column(m, m.nodes[idx as usize].column);
        });

        search_recursively(m, solution_buffer, solution_callback, instrumenter);

        foreachlink!(m; Skip Right; idx = row_idx; {
            uncover_column(m, m.nodes[idx as usize].column);
        });
        solution_buffer.pop();
    });

    uncover_column(m, col_idx);

    instrumenter.exit_search();
}

pub fn search(m: &mut Matrix,
              solution_callback: &mut impl FnMut(&[Index], &Matrix),
              instrumenter: &mut impl Instrument,
) {
    let mut solution_buffer = vec![];
    search_recursively(m, &mut solution_buffer, solution_callback, instrumenter);
}

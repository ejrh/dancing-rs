use crate::{foreachlink, Index, Matrix};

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

pub fn search(m: &mut Matrix, solution: &mut Vec<Index>) {
    let maybe_col_idx = choose_column(m);
    if maybe_col_idx.is_none() {
        //println!("Found solution: {:?}", solution);
        m.num_solutions += 1;
        return;
    }
    let col_idx = maybe_col_idx.unwrap();

    cover_column(m, col_idx);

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

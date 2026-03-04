use std::collections::{HashMap, HashSet};
use crate::{foreachlink, Index, Matrix};
use crate::search::uncover_column;

// Like the regular cover, but detect a primary column's size is reduced to 0
fn cover_column_and_check_forcing(m: &mut Matrix, col_idx: Index) -> Option<Index> {
    let mut forced_by = None;
    debug_assert!(m.is_header(&col_idx));
    debug_assert!(!m.headers[col_idx].covered);
    m.remove_horizontally(col_idx);
    m.headers[col_idx].covered = true;
    foreachlink!(m; Skip Down; row_idx = col_idx; {
        foreachlink!(m; Skip Right; idx = row_idx; {
            m.remove_vertically(idx);
            let h = &mut m.headers[m.nodes[idx].column];
            h.size -= 1;
            if h.primary && h.size == 0 {
                forced_by = Some(m.nodes[idx].column);
            }
        });
    });
    forced_by
}

fn shorten_rows(m: &mut Matrix, col_idx: Index, forced_by: Index) {
    foreachlink!(m; Skip Down; row_idx = col_idx; {
        // if the row includes forced_by, remove it from this column
        // if the row does not, the entire option should be removed
        if m.right_from(row_idx).any(|idx| m.nodes[idx].column == forced_by) {
            m.remove_vertically(row_idx);
            m.remove_horizontally(row_idx);
            m.headers[col_idx].size -= 1;
        } else {
            foreachlink!(m; Skip Right; idx = row_idx; {
                m.remove_vertically(idx);
                m.headers[m.nodes[idx].column].size -= 1;
            });
        }
    });
}

pub fn optimise(m: &mut Matrix) {
    let known_rows = m.all_rows().collect::<HashSet<_>>();
    let known_rows = known_rows.iter().map(|&idx| m.right_from(idx).min().unwrap_or(idx)).collect::<HashSet<_>>();
    for kr in &known_rows {
        if m.canonical_row(*kr) != *kr {
            panic!("argh");
        }
    }

    let mut blocking_rows = HashSet::new();
    foreachlink!(m; Skip Right; col_idx = 0; {
        // Check whether this column is *forced* by some other primary column
        if let Some(forced_by) = cover_column_and_check_forcing(m, col_idx) {
            // println!("{} \"{}\", forced by {} \"{}\"", col_idx, m.headers[col_idx].name, forced_by, m.headers[forced_by].name);
            uncover_column(m, col_idx);
            shorten_rows(m, col_idx, forced_by);
            m.remove_horizontally(col_idx);
            continue;
        }

        // Check for rows that *block* other columns
        // Note: I wrote this logic myself instead of using Knuth's, and would not be surprised
        // if if needed further work
        if m.headers[col_idx].primary {
            foreachlink!(m; Skip Down; row_idx = col_idx; {
                if m.canonical_row(row_idx) != row_idx {
                    continue;
                }
                let row_columns = m.right_from(row_idx).map(|idx| m.nodes[idx].column).collect::<HashSet<_>>();

                foreachlink!(m; Skip Right; idx = row_idx; {
                    if let Some(blocked) = cover_column_and_check_forcing(m, m.nodes[idx].column) {
                        if !row_columns.contains(&blocked) {
                            // println!("Row {} blocks column {blocked} {}", m.canonical_row(row_idx), m.headers[blocked].name);
                            blocking_rows.insert(m.canonical_row(row_idx));
                        }
                    }

                    uncover_column(m, m.nodes[idx].column);
                });
            });
        }

        uncover_column(m, col_idx);
    });

    let mut blocking_rows = blocking_rows.into_iter().collect::<Vec<_>>();
    blocking_rows.sort();
    for row_idx in blocking_rows {
        // println!("Removing row {}", row_idx);
        foreachlink!(m; All Right; idx = row_idx; {
            m.remove_vertically(idx);
            m.headers[m.nodes[idx].column].size -= 1;
        });
    }

    if cfg!(debug_assertions) {
        for col_idx in m.right_from(0) {
            assert!(!m.headers[col_idx].covered);
            assert_eq!(m.headers[col_idx].size, m.down_from(col_idx).skip(1).count() as u32);
        }
    }
}

pub fn compress(m: &mut Matrix) {
    let mut new_m = Matrix::new();

    // Sort the columns, with the primary ones at the front, and then ordered by size
    let mut columns = m.right_from(0)
        .skip(1)
        .collect::<Vec<_>>();
    columns.sort_by_key(|idx| { let h = &m.headers[*idx]; (!h.primary, u32::MAX - h.size) });

    // Build a map from the old column index to the new index
    let mut column_map = HashMap::new();
    for idx in &columns {
        let h = &m.headers[*idx];
        let new_idx = new_m.add_column(h.name.clone(), h.primary);
        column_map.insert(*idx, new_idx);
    }

    // Copy the visible rows over, mapping them to the new columns (in the correct order!)
    for row_idx in m.all_rows() {
        let cols = m.right_from(row_idx).collect::<Vec<_>>();
        let mut new_cols = cols.iter().map(|c| column_map[&m.nodes[*c].column]).collect::<Vec<_>>();
        new_cols.sort();
        new_m.add_row(&new_cols);
    }

    std::mem::swap(m, &mut new_m);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_optimise_columns() {
        // A matrix where A forces B but not C
        let mut m = Matrix::new();
        let a = m.add_column("A".to_owned(), true);
        let b = m.add_column("B".to_owned(), true);
        let c = m.add_column("C".to_owned(), true);
        m.add_row(&[a, b, c]);
        m.add_row(&[a, b]);
        m.add_row(&[b, c]);
        m.add_row(&[c]);

        optimise(&mut m);

        assert_eq!(vec!["ROOT", "A", "C"], m.right_from(0).map(|idx| &m.headers[idx].name).collect::<Vec<_>>());
    }

    #[test]
    /* From Knuth TAOCP vol 4b, p 66, formula (6) */
    fn test_knuth_example() {
        let mut m = Matrix::new();
        let [a,b,c,d,e,f,g] = ["a", "b", "c", "d", "e", "f", "g"]
            .map(|n| m.add_column(n.to_owned(), true));
        m.add_row(&[c, e]);
        m.add_row(&[a, d, g]);
        m.add_row(&[b, c, f]);
        m.add_row(&[a, d, f]);
        m.add_row(&[b, g]);
        m.add_row(&[d, e, g]);

        optimise(&mut m);

        // Expect that column "d" was removed (as it is forced by "a")
        assert_eq!(vec!["ROOT", "a", "b", "c", "e", "f", "g"], m.right_from(0).map(|idx| &m.headers[idx].name).collect::<Vec<_>>());
        // Expect that row "d e g" was removed (as it blocks column "a")
        let num_rows = m.all_rows().count();
        assert_eq!(num_rows, 5);
    }
}

use super::flatten::Row;
use sentez_types::InstanceId;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nav {
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    Select(InstanceId),
    Expand(InstanceId),
    Collapse(InstanceId),
    Nothing,
}

/// Keyboard navigation over the visible rows, as in Studio's tree views.
pub fn navigate(rows: &[Row], current: Option<InstanceId>, nav: Nav) -> Move {
    if rows.is_empty() {
        return Move::Nothing;
    }
    let index = current.and_then(|c| rows.iter().position(|r| r.id == c));
    let Some(i) = index else {
        return Move::Select(match nav {
            Nav::End | Nav::Up => rows[rows.len() - 1].id,
            _ => rows[0].id,
        });
    };
    let row = &rows[i];
    match nav {
        Nav::Up => Move::Select(rows[i.saturating_sub(1)].id),
        Nav::Down => Move::Select(rows[(i + 1).min(rows.len() - 1)].id),
        Nav::Home => Move::Select(rows[0].id),
        Nav::End => Move::Select(rows[rows.len() - 1].id),
        Nav::Right => {
            if row.has_children && !row.open {
                Move::Expand(row.id)
            } else if row.has_children {
                rows.get(i + 1)
                    .map_or(Move::Nothing, |next| Move::Select(next.id))
            } else {
                Move::Nothing
            }
        }
        Nav::Left => {
            if row.has_children && row.open {
                Move::Collapse(row.id)
            } else {
                row.parent.map_or(Move::Nothing, Move::Select)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<Row> {
        let r = |id: u64, depth: usize, parent: Option<u64>, has_children: bool, open: bool| Row {
            id: InstanceId(id),
            depth,
            parent: parent.map(InstanceId),
            has_children,
            open,
        };
        vec![
            r(1, 0, None, true, true),
            r(2, 1, Some(1), false, false),
            r(3, 0, None, true, false),
        ]
    }

    #[test]
    fn up_and_down_clamp_at_the_ends() {
        let rows = rows();
        assert_eq!(
            navigate(&rows, Some(InstanceId(1)), Nav::Up),
            Move::Select(InstanceId(1))
        );
        assert_eq!(
            navigate(&rows, Some(InstanceId(1)), Nav::Down),
            Move::Select(InstanceId(2))
        );
        assert_eq!(
            navigate(&rows, Some(InstanceId(3)), Nav::Down),
            Move::Select(InstanceId(3))
        );
    }

    #[test]
    fn right_expands_then_descends_and_left_collapses_then_ascends() {
        let rows = rows();
        assert_eq!(
            navigate(&rows, Some(InstanceId(3)), Nav::Right),
            Move::Expand(InstanceId(3))
        );
        assert_eq!(
            navigate(&rows, Some(InstanceId(1)), Nav::Right),
            Move::Select(InstanceId(2))
        );
        assert_eq!(
            navigate(&rows, Some(InstanceId(1)), Nav::Left),
            Move::Collapse(InstanceId(1))
        );
        assert_eq!(
            navigate(&rows, Some(InstanceId(2)), Nav::Left),
            Move::Select(InstanceId(1))
        );
    }

    #[test]
    fn nothing_selected_starts_at_an_end() {
        let rows = rows();
        assert_eq!(
            navigate(&rows, None, Nav::Down),
            Move::Select(InstanceId(1))
        );
        assert_eq!(navigate(&rows, None, Nav::Up), Move::Select(InstanceId(3)));
    }
}

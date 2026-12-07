use sentez_types::InstanceId;

/// Studio's click rules: plain click selects one, Ctrl toggles, Shift selects the range from the anchor.
pub fn click(
    selection: &mut Vec<InstanceId>,
    anchor: &mut Option<InstanceId>,
    order: &[InstanceId],
    id: InstanceId,
    ctrl: bool,
    shift: bool,
) {
    let range = shift
        .then(|| {
            let from = order.iter().position(|r| Some(*r) == *anchor)?;
            let to = order.iter().position(|r| *r == id)?;
            Some(order[from.min(to)..=from.max(to)].to_vec())
        })
        .flatten();
    if let Some(range) = range {
        if !ctrl {
            selection.clear();
        }
        for r in range {
            if !selection.contains(&r) {
                selection.push(r);
            }
        }
        selection.retain(|s| *s != id);
        selection.push(id);
    } else if ctrl {
        match selection.iter().position(|s| *s == id) {
            Some(i) => {
                selection.remove(i);
            }
            None => selection.push(id),
        }
        *anchor = Some(id);
    } else {
        *selection = vec![id];
        *anchor = Some(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(n: u64) -> Vec<InstanceId> {
        (1..=n).map(InstanceId).collect()
    }

    #[test]
    fn plain_click_replaces_the_selection() {
        let order = ids(5);
        let (mut sel, mut anchor) = (vec![order[0], order[1]], None);
        click(&mut sel, &mut anchor, &order, order[3], false, false);
        assert_eq!(sel, [order[3]]);
        assert_eq!(anchor, Some(order[3]));
    }

    #[test]
    fn ctrl_click_toggles() {
        let order = ids(5);
        let (mut sel, mut anchor) = (vec![order[0]], Some(order[0]));
        click(&mut sel, &mut anchor, &order, order[2], true, false);
        assert_eq!(sel, [order[0], order[2]]);
        click(&mut sel, &mut anchor, &order, order[0], true, false);
        assert_eq!(sel, [order[2]]);
    }

    #[test]
    fn shift_click_selects_the_range_either_way() {
        let order = ids(6);
        let (mut sel, mut anchor) = (vec![order[1]], Some(order[1]));
        click(&mut sel, &mut anchor, &order, order[4], false, true);
        assert_eq!(sel.len(), 4);
        assert_eq!(sel.last(), Some(&order[4]));
        let (mut sel, mut anchor) = (vec![order[4]], Some(order[4]));
        click(&mut sel, &mut anchor, &order, order[2], false, true);
        assert_eq!(sel.len(), 3);
        assert_eq!(anchor, Some(order[4]));
    }

    #[test]
    fn ctrl_shift_extends_an_existing_selection() {
        let order = ids(8);
        let (mut sel, mut anchor) = (vec![order[0]], Some(order[3]));
        click(&mut sel, &mut anchor, &order, order[5], true, true);
        assert!(sel.contains(&order[0]) && sel.contains(&order[4]) && sel.contains(&order[5]));
    }
}

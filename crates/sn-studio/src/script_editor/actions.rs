use super::buffer::{Buffer, Cursor};

pub fn select_current_lines(buf: &mut Buffer) {
    let ranges: Vec<Cursor> = buf
        .cursors
        .iter()
        .map(|c| {
            let s = buf.line_start(c.head);
            let e = (buf.line_end(c.head) + 1).min(buf.chars.len());
            Cursor { anchor: s, head: e }
        })
        .collect();
    buf.cursors = ranges;
    buf.normalize();
}

/// Alt+Up / Alt+Down: swaps the cursor's line with its neighbour.
pub fn move_lines(buf: &mut Buffer, up: bool) {
    let head = buf.cursors[0].head;
    let (s, e) = (buf.line_start(head), buf.line_end(head));
    let col = head - s;
    if up {
        if s == 0 {
            return;
        }
        let ps = buf.line_start(s - 1);
        let (a, b): (Vec<char>, Vec<char>) =
            (buf.chars[ps..s - 1].to_vec(), buf.chars[s..e].to_vec());
        let joined: String = b.iter().chain(['\n'].iter()).chain(a.iter()).collect();
        buf.replace_range(ps, e, &joined);
        buf.cursors = vec![Cursor::at(ps + col)];
    } else {
        if e >= buf.chars.len() {
            return;
        }
        let ne = buf.line_end(e + 1);
        let (a, b): (Vec<char>, Vec<char>) =
            (buf.chars[s..e].to_vec(), buf.chars[e + 1..ne].to_vec());
        let joined: String = b.iter().chain(['\n'].iter()).chain(a.iter()).collect();
        buf.replace_range(s, ne, &joined);
        buf.cursors = vec![Cursor::at(s + b.len() + 1 + col)];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_swap_with_their_neighbours() {
        let mut b = Buffer::new("a\nb\nc");
        b.cursors = vec![Cursor::at(2)];
        move_lines(&mut b, true);
        assert_eq!(b.text(), "b\na\nc");
        move_lines(&mut b, false);
        assert_eq!(b.text(), "a\nb\nc");
    }
}

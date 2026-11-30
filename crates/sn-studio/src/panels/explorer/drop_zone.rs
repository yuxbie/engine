use crate::config;
use egui::Rect;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zone {
    Above,
    Into,
    Below,
}

/// Top and bottom edges of a row mean "next to it", the middle means "into it".
pub fn zone(rect: Rect, y: f32) -> Zone {
    let edge = rect.height() * config::explorer().drop_edge_fraction;
    if y < rect.min.y + edge {
        Zone::Above
    } else if y > rect.max.y - edge {
        Zone::Below
    } else {
        Zone::Into
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn row_is_split_into_three_zones() {
        let r = Rect::from_min_max(pos2(0.0, 100.0), pos2(200.0, 120.0));
        assert_eq!(zone(r, 101.0), Zone::Above);
        assert_eq!(zone(r, 110.0), Zone::Into);
        assert_eq!(zone(r, 119.0), Zone::Below);
    }
}

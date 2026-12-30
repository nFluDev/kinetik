//! Where the mini window goes (REQ-044). Pure; coordinates are AppKit's
//! (origin bottom-left, y up).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Gap from the screen's top-right corner for a window never moved before.
const MARGIN: f64 = 24.0;

impl Rect {
    fn overlap(&self, other: &Rect) -> f64 {
        let width = (self.x + self.width).min(other.x + other.width) - self.x.max(other.x);
        let height = (self.y + self.height).min(other.y + other.height) - self.y.max(other.y);
        width.max(0.0) * height.max(0.0)
    }

    fn distance(&self, other: &Rect) -> f64 {
        let dx = (self.x + self.width / 2.0) - (other.x + other.width / 2.0);
        let dy = (self.y + self.height / 2.0) - (other.y + other.height / 2.0);
        dx.hypot(dy)
    }
}

/// The window's origin. A saved position is kept while at least half of the
/// window is visible; otherwise it is pulled fully onto the closest screen.
/// `screens` are the usable areas, main screen first.
pub fn place(saved: Option<(f64, f64)>, size: (f64, f64), screens: &[Rect]) -> Option<(f64, f64)> {
    let main = screens.first()?;
    let (width, height) = size;
    let Some((x, y)) = saved.filter(|(x, y)| x.is_finite() && y.is_finite()) else {
        return Some((
            main.x + main.width - width - MARGIN,
            main.y + main.height - height - MARGIN,
        ));
    };
    let window = Rect {
        x,
        y,
        width,
        height,
    };
    let visible: f64 = screens.iter().map(|screen| window.overlap(screen)).sum();
    if visible >= width * height / 2.0 {
        return Some((x, y));
    }
    let target = screens.iter().min_by(|a, b| {
        (window.overlap(b).total_cmp(&window.overlap(a)))
            .then(window.distance(a).total_cmp(&window.distance(b)))
    })?;
    Some((
        x.min(target.x + target.width - width).max(target.x),
        y.min(target.y + target.height - height).max(target.y),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (f64, f64) = (168.0, 104.0);
    const MAIN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1440.0,
        height: 875.0,
    };
    const RIGHT: Rect = Rect {
        x: 1440.0,
        y: 0.0,
        width: 1920.0,
        height: 1055.0,
    };

    #[test]
    fn first_launch_sits_top_right_of_the_main_screen() {
        assert_eq!(place(None, SIZE, &[MAIN, RIGHT]), Some((1248.0, 747.0)));
    }

    #[test]
    fn a_visible_position_is_kept() {
        for saved in [
            (100.0, 100.0),
            (2000.0, 500.0),
            (1360.0, 100.0),
            (-80.0, 0.0),
        ] {
            assert_eq!(place(Some(saved), SIZE, &[MAIN, RIGHT]), Some(saved));
        }
    }

    #[test]
    fn a_removed_monitor_pulls_the_window_back() {
        assert_eq!(
            place(Some((2000.0, 900.0)), SIZE, &[MAIN]),
            Some((1272.0, 771.0))
        );
        assert_eq!(
            place(Some((-900.0, -50.0)), SIZE, &[MAIN]),
            Some((0.0, 0.0))
        );
    }

    #[test]
    fn a_mostly_hidden_window_is_pulled_in() {
        assert_eq!(
            place(Some((-160.0, 100.0)), SIZE, &[MAIN]),
            Some((0.0, 100.0))
        );
    }

    #[test]
    fn broken_numbers_and_no_screens_are_handled() {
        assert_eq!(
            place(Some((f64::NAN, 0.0)), SIZE, &[MAIN]),
            place(None, SIZE, &[MAIN])
        );
        assert_eq!(place(None, SIZE, &[]), None);
    }
}

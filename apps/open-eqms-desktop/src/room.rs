//! How much room the window has. A small or enlarged screen gets the same things drawn
//! closer: the window opens no larger than the screen, and below the designed size the bar
//! shows pictures without words and the columns and lists take less.

/// The size the window is designed for.
pub const DESIGNED: (i32, i32) = (1500, 860);
/// The smallest size at which nothing lies over something else.
pub const SMALLEST: (i32, i32) = (1100, 620);
/// The height of the title bar the system draws above the window.
const TITLE_BAR: i32 = 32;
/// What is left free around a window that has to be made smaller.
const EDGE: i32 = 8;

/// What the window has room for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Room {
    /// The bar has no room for the words beside the pictures.
    pub narrow: bool,
    /// The columns have no room for their full lists.
    pub low: bool,
    /// The width in steps of a hundred: a text that wraps is measured again at each step.
    step: i32,
}

pub fn of(width: i32, height: i32) -> Room {
    Room {
        narrow: width < DESIGNED.0,
        low: height < 800,
        step: width / 100,
    }
}

/// Where the window opens in the work area of a screen (x, y, width, height): at the designed
/// size in the middle of it, or as large as the area allows.
pub fn opening(work: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    let (x, y, width, height) = work;
    let w = DESIGNED.0.min(width - EDGE);
    let h = DESIGNED.1.min(height - TITLE_BAR - EDGE);
    (
        x + (width - w) / 2,
        y + TITLE_BAR + (height - TITLE_BAR - h) / 2,
        w,
        h,
    )
}

/// The smallest size a person can give the window on that screen.
pub fn smallest(work: (i32, i32, i32, i32)) -> (i32, i32) {
    let (_, _, w, h) = opening(work);
    (SMALLEST.0.min(w), SMALLEST.1.min(h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_inside_the_screen() {
        // A large screen: the designed size, in the middle.
        assert_eq!(opening((0, 0, 1920, 1032)), (210, 102, 1500, 860));
        // Enlarged to 125 and to 150 percent: all of the window and its title bar are on it.
        for work in [(0, 0, 1536, 816), (0, 0, 1280, 680), (1920, 0, 1366, 728)] {
            let (x, y, w, h) = opening(work);
            assert!(x >= work.0 && x + w <= work.0 + work.2, "{work:?}");
            assert!(
                y - TITLE_BAR >= work.1 && y + h <= work.1 + work.3,
                "{work:?}"
            );
        }
        // The window can always be made at least as small as it was opened.
        assert_eq!(smallest((0, 0, 1920, 1032)), SMALLEST);
        assert_eq!(smallest((0, 0, 1024, 600)), (1016, 560));
    }

    #[test]
    fn room_is_told_by_the_size() {
        assert!(!of(1500, 860).narrow && !of(1500, 860).low);
        assert!(of(1366, 700).narrow && of(1366, 700).low);
    }
}

//! Where the settings and components pages scroll to bring a located card
//! into view.

/// The vertical scroll offset that shows a card inside the viewport, moving
/// the page as little as needed. `offset` is the current offset (0 at the
/// top, negative down the page) and `max_offset` how far the page scrolls
/// (positive). `viewport` and `card` are `(top, bottom)` in the same
/// on-screen coordinates. `margin` is kept clear at both edges of the
/// viewport; a card taller than that room shows its top.
pub fn reveal_offset(
    offset: f32,
    max_offset: f32,
    viewport: (f32, f32),
    card: (f32, f32),
    margin: f32,
) -> f32 {
    let (view_top, view_bottom) = viewport;
    let (card_top, card_bottom) = card;
    let top = view_top + margin;
    let bottom = (view_bottom - margin).max(top);
    let tall = card_bottom - card_top > bottom - top;
    let delta = if tall || card_top < top {
        top - card_top
    } else if card_bottom > bottom {
        bottom - card_bottom
    } else {
        0.
    };
    (offset + delta).clamp(-max_offset.max(0.), 0.)
}

#[cfg(test)]
mod tests {
    use super::reveal_offset;

    #[test]
    fn card_in_view_keeps_the_offset() {
        assert_eq!(
            reveal_offset(-200., 1000., (0., 600.), (100., 180.), 16.),
            -200.
        );
    }

    #[test]
    fn card_below_scrolls_up_just_enough() {
        assert_eq!(
            reveal_offset(-200., 1000., (0., 600.), (500., 640.), 16.),
            -256.
        );
    }

    #[test]
    fn card_above_scrolls_down_just_enough() {
        assert_eq!(
            reveal_offset(-200., 1000., (0., 600.), (-50., 30.), 16.),
            -134.
        );
    }

    #[test]
    fn scroll_stays_within_the_page() {
        assert_eq!(reveal_offset(-10., 1000., (0., 600.), (-30., 40.), 16.), 0.);
        assert_eq!(
            reveal_offset(-900., 1000., (0., 600.), (590., 700.), 16.),
            -1000.
        );
    }

    #[test]
    fn tall_card_shows_its_top() {
        assert_eq!(
            reveal_offset(-100., 1000., (0., 400.), (200., 900.), 16.),
            -284.
        );
    }
}

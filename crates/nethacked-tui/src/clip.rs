//! The rows of the map a short terminal shows: C's tty clips the map over the
//! status lines and scrolls it after the hero, or after the cursor of a
//! question. State of the terminal's view alone, not saved.

/// C `ROWNO`.
const ROWS: usize = nethacked_sim::ROWNO;

/// C's `clipy` and `clipymax`, and the size they were set for.
// C: wintty.c setclipped, newclipping
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Clip {
    top: usize,
    bottom: usize,
    set_for: (u16, u16),
}

impl Clip {
    /// The first map row shown and how many, on a terminal `rows` high with
    /// `status` lines under the map and the hero or the cursor on row `y`;
    /// `None` when the whole map has room.
    // C: wintty.c tty_cliparound (its vertical half)
    pub(crate) fn around(&mut self, rows: u16, status: u16, y: usize) -> Option<(usize, usize)> {
        if usize::from(rows) >= 1 + ROWS + usize::from(status) {
            *self = Self::default();
            return None;
        }
        let view = usize::from(rows.saturating_sub(1 + status));
        if self.set_for != (rows, status) {
            *self = Self {
                top: 0,
                bottom: view,
                set_for: (rows, status),
            };
        }
        if y < self.top + 2 {
            self.top = y.saturating_sub(view / 2);
            self.bottom = self.top + view;
        } else if y + 2 > self.bottom {
            self.bottom = ROWS.min(self.bottom + view / 2);
            self.top = self.bottom.saturating_sub(view);
        }
        Some((self.top, view))
    }
}

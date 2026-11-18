//! Winding numbers for many areas at once.

use linesweeper::topology::WindingNumber;

/// Each area's winding number, sparse: `(area, winding)` sorted by area,
/// with no zero entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Windings(Vec<(u32, i32)>);

impl Windings {
    pub fn get(&self, area: u32) -> i32 {
        self.0
            .binary_search_by_key(&area, |e| e.0)
            .map_or(0, |i| self.0[i].1)
    }

    /// The areas with a nonzero winding number.
    pub fn areas(&self) -> impl Iterator<Item = u32> + '_ {
        self.0.iter().map(|e| e.0)
    }
}

impl std::ops::AddAssign for Windings {
    fn add_assign(&mut self, rhs: Self) {
        for (area, n) in rhs.0 {
            match self.0.binary_search_by_key(&area, |e| e.0) {
                Ok(i) => {
                    self.0[i].1 += n;
                    if self.0[i].1 == 0 {
                        self.0.remove(i);
                    }
                }
                Err(i) => self.0.insert(i, (area, n)),
            }
        }
    }
}

impl std::ops::Add for Windings {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self {
        self += rhs;
        self
    }
}

impl WindingNumber for Windings {
    type Tag = u32;

    fn single(tag: u32, positive: bool) -> Self {
        Self(vec![(tag, if positive { 1 } else { -1 })])
    }

    fn of_tag(&self, tag: u32) -> Self {
        Self(self.0.iter().copied().filter(|e| e.0 == tag).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adding_cancels_to_nothing() {
        let mut w = Windings::single(3, true) + Windings::single(1, true);
        assert_eq!(w.get(3), 1);
        w += Windings::single(3, false);
        assert_eq!(w, Windings::single(1, true));
        assert_eq!(w.areas().collect::<Vec<_>>(), [1]);
    }
}

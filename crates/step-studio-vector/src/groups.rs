//! Pipeline step 3: fills that look the same are one detected colour.

use crate::oklab::oklab;
use step_studio_domain::{Oklab, Result, Rgb};
use step_studio_ports::{NEAR_BLACK_MAX, SAME_COLOUR_MAX};

/// The colour a fill counts as: black when red, green and blue are all at
/// most [`NEAR_BLACK_MAX`], as colour detection treats image pixels, and
/// otherwise its own. OKLab spreads the darkest tones far apart (`#020101`
/// is 7 ΔE from `#000000`), so near blacks need this rule to group.
pub(crate) fn colour_of(fill: Rgb) -> Result<Oklab> {
    if fill.r.max(fill.g).max(fill.b) <= NEAR_BLACK_MAX {
        Oklab::new(0.0, 0.0, 0.0)
    } else {
        oklab(fill)
    }
}

/// Which detected colour each fill belongs to.
pub(crate) struct Groups {
    /// Each fill's group.
    pub of_fill: Vec<usize>,
    /// How many groups there are.
    pub count: usize,
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// Groups fills whose colours ([`colour_of`]) are within [`SAME_COLOUR_MAX`]
/// ΔE of each other, directly or through a chain of fills. Groups are
/// numbered in the order of their first fill, so fills that are all far
/// apart keep their own numbers.
pub(crate) fn groups(fills: &[Rgb]) -> Result<Groups> {
    let colours: Vec<Oklab> = fills.iter().map(|&f| colour_of(f)).collect::<Result<_>>()?;
    let mut parent: Vec<usize> = (0..fills.len()).collect();
    for i in 0..colours.len() {
        for j in i + 1..colours.len() {
            if colours[i].delta_e(colours[j]).0 <= SAME_COLOUR_MAX {
                let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                parent[a.max(b)] = a.min(b);
            }
        }
    }
    // Each root is its group's first fill, so numbering roots in fill order
    // numbers groups by their first fill.
    let mut number = vec![usize::MAX; fills.len()];
    let mut count = 0;
    let of_fill = (0..fills.len())
        .map(|i| {
            let r = root(&mut parent, i);
            if number[r] == usize::MAX {
                number[r] = count;
                count += 1;
            }
            number[r]
        })
        .collect();
    Ok(Groups { of_fill, count })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(r: u8, g: u8, b: u8) -> Rgb {
        Rgb { r, g, b }
    }

    #[test]
    fn near_fills_group_and_far_ones_dont() {
        // Two traced light blues 1 unit apart, a red, and a blue chain.
        let fills = [
            rgb(0x85, 0xb9, 0xdb),
            rgb(255, 0, 0),
            rgb(0x86, 0xba, 0xdc),
            rgb(0x88, 0xbe, 0xe0),
        ];
        let g = groups(&fills).unwrap();
        assert_eq!(g.of_fill, [0, 1, 0, 0]);
        assert_eq!(g.count, 2);
    }

    #[test]
    fn a_chain_groups_even_when_its_ends_are_far_apart() {
        // Greys 3 units apart: each pair is close, the ends aren't.
        let fills: Vec<Rgb> = (0..6)
            .map(|i| rgb(100 + 3 * i, 100 + 3 * i, 100 + 3 * i))
            .collect();
        let first = oklab(fills[0]).unwrap();
        let last = oklab(fills[5]).unwrap();
        assert!(first.delta_e(last).0 > SAME_COLOUR_MAX);
        assert_eq!(groups(&fills).unwrap().count, 1);
    }

    fn hex(v: u32) -> Rgb {
        rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }

    #[test]
    fn near_blacks_are_black() {
        // Charmander's default black and its traced blacks: far apart in
        // ΔE for how alike they look.
        let fills: Vec<Rgb> = [
            0x000000, 0x010203, 0x010405, 0x010406, 0x020101, 0x020201, 0x040201, 0x040404,
            0x050504, 0x060402, 0x070302, 0x070402,
        ]
        .map(hex)
        .to_vec();
        let black = oklab(fills[0]).unwrap();
        assert!(black.delta_e(oklab(fills[4]).unwrap()).0 > 7.0);
        assert_eq!(groups(&fills).unwrap().count, 1);
        assert_eq!(colour_of(hex(0x202020)).unwrap(), black);
        assert_ne!(colour_of(hex(0x212020)).unwrap(), black);
    }

    #[test]
    fn two_close_greens_stay_apart() {
        // Charmander's olive leaves and its dark green foliage: 3.6 ΔE.
        let fills = [hex(0x616c3b), hex(0x496f4f)];
        assert_eq!(groups(&fills).unwrap().count, 2);
    }

    #[test]
    fn far_fills_keep_their_numbers() {
        let fills = [rgb(255, 0, 0), rgb(0, 255, 0), rgb(0, 0, 255)];
        let g = groups(&fills).unwrap();
        assert_eq!(g.of_fill, [0, 1, 2]);
        assert_eq!(g.count, 3);
    }
}

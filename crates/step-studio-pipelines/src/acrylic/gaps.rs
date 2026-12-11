//! Refusing an SVG whose lines don't close into an outline
//! (`specs/acrylic-flat-to-paint.md`, "From an SVG" → "Gaps").
//!
//! The base fills only the outside areas the lines fully close, so a gap of
//! any width leaves the area behind it with no base. Two rules find gaps:
//! [`GapSettings::NARROW`] for a line that almost meets itself, and
//! [`GapSettings::WIDE`] for an outline left unfinished.

use step_studio_domain::{Error, Gap, GapSettings, LabelMap, Result};
use step_studio_ports::GapFinder;

/// The gaps in the lines of `labels`, the detected label map of an SVG in
/// image space, by both rules, ordered top first.
pub fn find(finder: &dyn GapFinder, labels: &LabelMap) -> Result<Vec<Gap>> {
    let narrow = finder.find(labels, &GapSettings::NARROW)?;
    let wide = finder.find(labels, &GapSettings::WIDE)?;
    Ok(merge(narrow, wide))
}

/// Both rules' gaps, a wide break within [`GapSettings::WIDE`]'s width of a
/// narrow gap being that gap seen again, ordered top first.
fn merge(narrow: Vec<Gap>, wide: Vec<Gap>) -> Vec<Gap> {
    let reach = GapSettings::WIDE.width.0;
    let near = |a: &Gap, b: &Gap| (a.at.x.0 - b.at.x.0).hypot(a.at.y.0 - b.at.y.0) <= reach;
    let new: Vec<Gap> = wide
        .into_iter()
        .filter(|w| !narrow.iter().any(|n| near(n, w)))
        .collect();
    let mut gaps = narrow;
    gaps.extend(new);
    gaps.sort_by(|a, b| {
        a.at.y
            .0
            .total_cmp(&b.at.y.0)
            .then(a.at.x.0.total_cmp(&b.at.x.0))
    });
    gaps
}

/// Refuses `gaps` found in `labels`, saying where each one is; no gap
/// passes.
pub fn refuse(gaps: &[Gap], labels: &LabelMap) -> Result<()> {
    if gaps.is_empty() {
        return Ok(());
    }
    let scale = f64::from(labels.upscale().get());
    let width = f64::from(labels.width()) / scale;
    let height = f64::from(labels.height()) / scale;
    let places: Vec<String> = gaps
        .iter()
        .map(|gap| place(gap.at.x.0 / width, gap.at.y.0 / height))
        .collect();
    let (count, them) = if gaps.len() == 1 {
        ("a gap".to_string(), "it")
    } else {
        (format!("{} gaps", gaps.len()), "each")
    };
    Err(Error::InvalidInput(format!(
        "the lines don't close into an outline: {count} ({}) would leave the outside \
         behind {them} with no base. Close {them}, so the lines make a closed shape",
        places.join("; "),
    )))
}

/// Where a point lies, by thirds of the art, with its position in percent:
/// "near the top left, 22% across and 8% down".
fn place(across: f64, down: f64) -> String {
    let third = |t: f64| ((t * 3.0).floor().clamp(0.0, 2.0)) as usize;
    let row = ["top", "", "bottom"][third(down)];
    let column = ["left", "", "right"][third(across)];
    let words = match (row, column) {
        ("", "") => "middle".to_string(),
        ("", side) | (side, "") => side.to_string(),
        (row, column) => format!("{row} {column}"),
    };
    format!(
        "near the {words}, {:.0}% across and {:.0}% down",
        across * 100.0,
        down * 100.0
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use step_studio_domain::settings::TraceUpscale;
    use step_studio_domain::{Label, PxPoint};

    /// 100 × 50 source pixels at upscale 2.
    fn labels() -> LabelMap {
        let upscale = TraceUpscale::new(2).unwrap();
        LabelMap::new(200, 100, upscale, vec![Label::OUTSIDE; 20_000]).unwrap()
    }

    fn gap(x: f64, y: f64) -> Gap {
        Gap {
            at: PxPoint::new(x, y),
            behind: 100.0,
        }
    }

    #[test]
    fn no_gap_passes() {
        assert!(refuse(&[], &labels()).is_ok());
    }

    #[test]
    fn a_gap_is_refused_with_where_it_is() {
        let err = refuse(&[gap(22.0, 4.0)], &labels()).unwrap_err();
        let Error::InvalidInput(message) = err else {
            panic!("{err:?}");
        };
        assert!(message.contains("a gap (near"), "{message}");
        assert!(message.contains("no base"), "{message}");
        assert!(
            message.contains("near the top left, 22% across and 8% down"),
            "{message}"
        );
    }

    #[test]
    fn several_gaps_are_listed_in_order() {
        let err = refuse(&[gap(50.0, 25.0), gap(90.0, 45.0)], &labels()).unwrap_err();
        let Error::InvalidInput(message) = err else {
            panic!("{err:?}");
        };
        assert!(message.contains("2 gaps"), "{message}");
        assert!(
            message.contains("near the middle, 50% across and 50% down; near the bottom right, 90% across and 90% down"),
            "{message}"
        );
    }

    #[test]
    fn a_wide_break_near_a_narrow_gap_is_that_gap() {
        let narrow = vec![gap(500.0, 10.0)];
        let wide = vec![gap(560.0, 90.0), gap(100.0, 900.0)];
        assert_eq!(
            merge(narrow, wide),
            [gap(500.0, 10.0), gap(100.0, 900.0)],
            "the first wide break is 100 px away: the same gap"
        );
        assert_eq!(merge(vec![], vec![gap(1.0, 2.0)]), [gap(1.0, 2.0)]);
    }

    #[test]
    fn places_name_the_thirds() {
        assert!(place(0.5, 0.1).starts_with("near the top,"));
        assert!(place(0.1, 0.5).starts_with("near the left,"));
        assert!(place(1.0, 1.0).starts_with("near the bottom right,"));
    }
}

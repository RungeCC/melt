use crate::melt::repr::FontRepr;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct FontMetrics {
  pub(crate) em: u16,
  pub(crate) ascender: i16,
  pub(crate) descender: i16,
  pub(crate) line_gap: i16,
  pub(crate) height: i16,
  pub(crate) italic_angle: f32,
}

impl FontMetrics {
  pub(crate) fn from_repr(repr: &FontRepr) -> Self {
    let (ascender, descender, line_gap) =
      repr.line_metrics().unwrap_or((0, 0, 0));
    FontMetrics {
      em: repr.units_per_em(),
      ascender,
      descender,
      line_gap,
      // The ttf-parser `Face::height` equivalent.
      height: ascender - descender,
      italic_angle: repr.italic_angle(),
    }
  }
}

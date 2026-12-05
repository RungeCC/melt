use read_fonts::TableProvider;
use read_fonts::model::Font as ModelFont;
use read_fonts::tables::post;
use skrifa::FontRef;

pub(crate) struct FontRepr<'a> {
  pub(crate) font: FontRef<'a>,
  data: &'static [u8],
  index: u32,
}

impl FontRepr<'_> {
  pub(crate) fn new(data: &'static [u8], index: u32) -> Option<Self> {
    let font = FontRef::from_index(data, index).ok()?;
    Some(FontRepr { font, data, index })
  }

  pub(crate) fn model(&self) -> Option<ModelFont> {
    ModelFont::new(self.data, self.index)
  }

  pub(crate) fn units_per_em(&self) -> u16 {
    self.model().map_or(1000, |font| font.units_per_em())
  }

  pub(crate) fn post(&self) -> Option<post::Post<'_>> {
    self.font.post().ok()
  }

  /// The typst-selected line metrics: `OS/2` typo line when present,
  /// falling back to `hhea`. Returns
  /// `(ascender, descender, line_gap)` in font units, truncated like the
  /// ttf-parser `Face` accessors.
  #[allow(clippy::cast_possible_truncation)]
  pub(crate) fn line_metrics(&self) -> Option<(i16, i16, i16)> {
    let model = self.model()?;
    let metrics = model.metrics();
    let line = metrics.typo_line.or(metrics.hhea_line)?;
    Some((
      line.ascender.to_f64() as i16,
      line.descender.to_f64() as i16,
      line.line_gap.to_f64() as i16,
    ))
  }

  pub(crate) fn italic_angle(&self) -> f32 {
    self.post().map_or(0.0, |post| post.italic_angle().to_f32())
  }
}

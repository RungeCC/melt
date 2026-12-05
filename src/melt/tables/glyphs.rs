use crate::melt::repr::FontRepr;
use serde::{Deserialize, Serialize};
use skrifa::charmap::MapVariant;
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::raw::tables::hmtx::LongMetric;
use skrifa::raw::types::BigEndian;
use skrifa::{FontRef, GlyphId, GlyphId16, MetadataProvider};
use std::fmt::Write;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Point<T> {
  x: T,
  y: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PhantomPoints<T> {
  left: Point<T>,
  right: Point<T>,
  top: Point<T>,
  bottom: Point<T>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct BBox {
  x_min: f32,
  y_min: f32,
  x_max: f32,
  y_max: f32,
}

impl BBox {
  fn width(&self) -> f32 {
    self.x_max - self.x_min
  }

  fn height(&self) -> f32 {
    self.y_max - self.y_min
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SvgMetrics {
  x_origin: f32,
  y_origin: f32,
  width: f32,
  height: f32,
}

/// The advance and the side bearing of a glyph from a metrics table.
pub(crate) struct GlyphMetric {
  pub(crate) advance: u16,
  pub(crate) side_bearing: i16,
}

/// The ttf-parser metrics-table semantics shared by `hmtx` and `vmtx`:
/// `None` when the glyph id is out of range, the advance of the last
/// record applies to the remaining glyph ids, and their side bearing
/// comes from the trailing bearings array.
fn glyph_metric(
  metrics: &[LongMetric],
  bearings: &[BigEndian<i16>],
  glyph_id: GlyphId16,
) -> Option<GlyphMetric> {
  let glyph_id = usize::from(glyph_id.to_u16());
  if glyph_id >= metrics.len() + bearings.len() {
    return None;
  }

  let advance = match metrics.get(glyph_id) {
    Some(metric) => metric.advance(),
    None => metrics.last()?.advance(),
  };
  let side_bearing = match metrics.get(glyph_id) {
    Some(metric) => metric.side_bearing(),
    None => bearings.get(glyph_id - metrics.len())?.get(),
  };
  Some(GlyphMetric {
    advance,
    side_bearing,
  })
}
pub(crate) fn glyph_hor_metric(
  font: &FontRef<'_>,
  glyph_id: GlyphId16,
) -> Option<GlyphMetric> {
  let hmtx = font.hmtx().ok()?;
  glyph_metric(hmtx.h_metrics(), hmtx.left_side_bearings(), glyph_id)
}

/// Tracks the calculated bounding box of a glyph outline, including the
/// control points of the curve segments, mirroring the ttf-parser
/// calculated bounding box.
#[derive(Default)]
struct BBoxPen {
  bbox: Option<BBox>,
}

impl BBoxPen {
  fn extend(&mut self, x: f32, y: f32) {
    let bbox = self.bbox.get_or_insert(BBox {
      x_min: x,
      y_min: y,
      x_max: x,
      y_max: y,
    });
    bbox.x_min = bbox.x_min.min(x);
    bbox.y_min = bbox.y_min.min(y);
    bbox.x_max = bbox.x_max.max(x);
    bbox.y_max = bbox.y_max.max(y);
  }

  fn bbox(&self) -> Option<BBox> {
    self.bbox
  }
}

impl OutlinePen for BBoxPen {
  fn move_to(&mut self, x: f32, y: f32) {
    self.extend(x, y);
  }

  fn line_to(&mut self, x: f32, y: f32) {
    self.extend(x, y);
  }

  fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
    self.extend(cx0, cy0);
    self.extend(x, y);
  }

  fn curve_to(
    &mut self,
    cx0: f32,
    cy0: f32,
    cx1: f32,
    cy1: f32,
    x: f32,
    y: f32,
  ) {
    self.extend(cx0, cy0);
    self.extend(cx1, cy1);
    self.extend(x, y);
  }

  fn close(&mut self) {}
}

/// Outline pen that emits SVG path commands and tracks the calculated
/// bounding box of the glyph.
#[derive(Default)]
struct SvgBuilder {
  path: String,
  bbox: BBoxPen,
}

impl SvgBuilder {
  fn bbox(&self) -> Option<BBox> {
    self.bbox.bbox()
  }
}

impl OutlinePen for SvgBuilder {
  fn move_to(&mut self, x: f32, y: f32) {
    self.bbox.extend(x, y);
    write!(&mut self.path, "M {x} {y} ").unwrap();
  }

  fn line_to(&mut self, x: f32, y: f32) {
    self.bbox.extend(x, y);
    write!(&mut self.path, "L {x} {y} ").unwrap();
  }

  fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
    self.bbox.extend(cx0, cy0);
    self.bbox.extend(x, y);
    write!(&mut self.path, "Q {cx0} {cy0} {x} {y} ").unwrap();
  }

  fn curve_to(
    &mut self,
    cx0: f32,
    cy0: f32,
    cx1: f32,
    cy1: f32,
    x: f32,
    y: f32,
  ) {
    self.bbox.extend(cx0, cy0);
    self.bbox.extend(cx1, cy1);
    self.bbox.extend(x, y);
    write!(&mut self.path, "C {cx0} {cy0} {cx1} {cy1} {x} {y} ").unwrap();
  }

  fn close(&mut self) {
    write!(&mut self.path, "Z ").unwrap();
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct GlyphInfo {
  id: u16,
  name: Option<String>,
  bbox: Option<BBox>,
  phantom_points: Option<PhantomPoints<f32>>,
  pub(crate) y_origin: Option<i16>,
  pub(crate) vertical_advance: Option<u16>,
  pub(crate) horizontal_advance: Option<u16>,
  pub(crate) vertical_side_bearing: Option<i16>,
  pub(crate) horizontal_side_bearing: Option<i16>,

  is_color: bool,
}

impl GlyphInfo {
  pub(crate) fn id(&self) -> GlyphId16 {
    GlyphId16::new(self.id)
  }
  fn glyph_ver_metric(
    font: &FontRef<'_>,
    glyph_id: GlyphId16,
  ) -> Option<GlyphMetric> {
    let vmtx = font.vmtx().ok()?;
    glyph_metric(vmtx.v_metrics(), vmtx.top_side_bearings(), glyph_id)
  }
  /// the glyph, or the table default; `None` without a VORG table.
  fn glyph_y_origin(font: &FontRef<'_>, glyph_id: GlyphId16) -> Option<i16> {
    let vorg = font.vorg().ok()?;
    let metrics = vorg.vert_origin_y_metrics();
    Some(
      match metrics.binary_search_by(|metric| {
        metric.glyph_index().to_u16().cmp(&glyph_id.to_u16())
      }) {
        Ok(index) => metrics[index].vert_origin_y(),
        Err(_) => vorg.default_vert_origin_y(),
      },
    )
  }
  /// bounding box, `None` when the glyph has no outline.
  fn glyph_bounding_box(
    font: &FontRef<'_>,
    glyph_id: GlyphId16,
  ) -> Option<BBox> {
    let mut pen = BBoxPen::default();
    Self::draw_outline(font, glyph_id, &mut pen)?;
    pen.bbox()
  }

  fn draw_outline(
    font: &FontRef<'_>,
    glyph_id: GlyphId16,
    pen: &mut impl OutlinePen,
  ) -> Option<()> {
    let outline = font.outline_glyphs().get(GlyphId::from(glyph_id))?;
    outline
      .draw(
        DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
        pen,
      )
      .ok()?;
    Some(())
  }

  fn from_glyph_id(repr: &FontRepr, glyph_id: GlyphId16) -> Self {
    let font = &repr.font;
    let name = font
      .glyph_names()
      .get(GlyphId::from(glyph_id))
      // Synthesized names have no equivalent in the ttf-parser output.
      .filter(|name| !name.is_synthesized())
      .map(|name| name.as_str().to_string());
    let bbox = Self::glyph_bounding_box(font, glyph_id);
    let y_origin = Self::glyph_y_origin(font, glyph_id);
    let horizontal_metric = glyph_hor_metric(font, glyph_id);
    let vertical_metric = Self::glyph_ver_metric(font, glyph_id);
    // skrifa does not expose phantom points.
    let phantom_points = None;
    let is_color = font.color_glyphs().get(GlyphId::from(glyph_id)).is_some();

    Self {
      id: glyph_id.to_u16(),
      name,
      bbox,
      phantom_points,
      y_origin,
      vertical_advance: vertical_metric.as_ref().map(|metric| metric.advance),
      horizontal_advance: horizontal_metric
        .as_ref()
        .map(|metric| metric.advance),
      vertical_side_bearing: vertical_metric
        .as_ref()
        .map(|metric| metric.side_bearing),
      horizontal_side_bearing: horizontal_metric
        .as_ref()
        .map(|metric| metric.side_bearing),

      is_color,
    }
  }

  pub(crate) fn from_character(repr: &FontRepr, ch: char) -> Option<Self> {
    let glyph_id = GlyphId16::try_from(repr.font.charmap().map(ch)?).ok()?;
    Some(Self::from_glyph_id(repr, glyph_id))
  }

  #[allow(dead_code)]
  pub(crate) fn from_variantion(
    repr: &FontRepr,
    base_ch: char,
    variation_selector: char,
  ) -> Option<Self> {
    let glyph_id = match repr
      .font
      .charmap()
      .map_variant(base_ch, variation_selector)?
    {
      MapVariant::Variant(glyph_id) => GlyphId16::try_from(glyph_id).ok()?,
      // The selector is registered for this base character without a
      // specific mapping: the nominal glyph is used.
      MapVariant::UseDefault => {
        GlyphId16::try_from(repr.font.charmap().map(base_ch)?).ok()?
      }
    };
    Some(Self::from_glyph_id(repr, glyph_id))
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct GlyphsInfo(Vec<Option<GlyphInfo>>);

impl GlyphsInfo {
  pub(crate) fn from_option_iter(
    repr: &FontRepr,
    codes: impl Iterator<Item = Option<char>>,
  ) -> Self {
    let glyphs = codes.map(|code| GlyphInfo::from_character(repr, code?));
    GlyphsInfo(glyphs.collect())
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct GlyphShape {
  // A template of svg
  template: String,
  metrics: SvgMetrics,
}

impl GlyphShape {
  fn shape(repr: &FontRepr, glyph: &GlyphInfo) -> Option<GlyphShape> {
    let mut builder = SvgBuilder::default();
    let outline =
      repr.font.outline_glyphs().get(GlyphId::from(glyph.id()))?;
    outline
      .draw(
        DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
        &mut builder,
      )
      .ok()?;
    let bbox = builder.bbox()?;
    let width = bbox.width();
    let height = bbox.height();
    let y_origin = -bbox.y_max;
    let x_origin = bbox.x_min;
    #[rustfmt::skip]
    let svg = format!(
r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{{x_origin}} {{y_origin}} {{width}} {{height}}">
  <g transform="scale({{scale}}, -{{scale}})">
    <path d="{path_data}" fill="{{fill}}" fill-opacity="{{fill-opacity}}" stroke="{{stroke}}" stroke-width="{{stroke-width}}" {{extra}} />
  </g>
</svg>"#,
      path_data = builder.path
    );
    Some(GlyphShape {
      template: svg,
      metrics: SvgMetrics {
        x_origin,
        y_origin,
        width,
        height,
      },
    })
  }
}

impl GlyphShape {
  pub(crate) fn from_character_styled(
    repr: &FontRepr,
    ch: char,
  ) -> Option<Self> {
    let glyph = GlyphInfo::from_character(repr, ch)?;
    GlyphShape::shape(repr, &glyph)
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct GlyphsShapes(Vec<Option<GlyphShape>>);

impl GlyphsShapes {
  pub(crate) fn from_option_iter(
    repr: &FontRepr,
    codes: impl Iterator<Item = Option<char>>,
  ) -> Self {
    let glyph_shapes =
      codes.map(|code| GlyphShape::from_character_styled(repr, code?));
    GlyphsShapes(glyph_shapes.collect())
  }
}

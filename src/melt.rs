mod exceptions;
mod registry;
mod repr;
mod tables;
mod typst;

use std::collections::BTreeMap;

use repr::FontRepr;
use serde::{Deserialize, Serialize};
use tables::features::FontFeatures;
use tables::glyphs::{GlyphsInfo, GlyphsShapes};
use tables::metrics::FontMetrics;
use tables::names::FontNames;
use tables::scripts::FontScripts;
use typst::TypstFontIntrospection;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FontProperties {
  names: FontNames,
  scripts: FontScripts,
  features: FontFeatures,
}

impl FontProperties {
  fn from_repr(repr: &FontRepr) -> Self {
    FontProperties {
      names: FontNames::from_repr(repr),
      scripts: FontScripts::from_repr(repr),
      features: FontFeatures::from_repr(repr),
    }
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontInfo {
  properties: FontProperties,
  metrics: FontMetrics,
  typst: TypstFontIntrospection,
}

impl FontInfo {
  pub(crate) fn from_repr(repr: &FontRepr) -> Option<Self> {
    Some(FontInfo {
      properties: FontProperties::from_repr(repr),
      metrics: FontMetrics::from_repr(repr),
      typst: TypstFontIntrospection::from_repr(repr)?,
    })
  }
}

/// Appends every face of the given files to the persistent named container
/// of the plugin's linear memory. Must only be reached through typst's
/// `plugin.transition`; fonts are addressed by the names they were loaded
/// with in the `*_at` functions below.
pub fn load_fonts(fonts: Vec<(String, Vec<u8>)>) -> usize {
  registry::REGISTRY.load(fonts)
}

/// The names of every loaded font, sorted.
pub fn font_names() -> Vec<String> {
  registry::REGISTRY.names()
}

/// The number of faces of every loaded font, by name.
pub fn face_counts() -> BTreeMap<String, u32> {
  registry::REGISTRY.face_counts()
}

pub fn font_info_at(name: &str, index: usize) -> Option<FontInfo> {
  registry::REGISTRY
    .with_font(name, index, FontInfo::from_repr)
    .flatten()
}

pub fn glyphs_info_at(
  name: &str,
  index: usize,
  codes: impl Iterator<Item = Option<char>>,
) -> Option<GlyphsInfo> {
  registry::REGISTRY.with_font(name, index, |repr| {
    GlyphsInfo::from_option_iter(repr, codes)
  })
}

pub fn glyphs_shapes_at(
  name: &str,
  index: usize,
  codes: impl Iterator<Item = Option<char>>,
) -> Option<GlyphsShapes> {
  registry::REGISTRY.with_font(name, index, |repr| {
    GlyphsShapes::from_option_iter(repr, codes)
  })
}

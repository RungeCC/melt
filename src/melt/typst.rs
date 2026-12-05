//! This module provides Typst compatible font information, computed
//! directly from the read-fonts model layer without a typst-library
//! dependency.
use super::exceptions::find_exception;
use super::repr::FontRepr;
use super::tables::names::typographic_family;
use read_fonts::model::Font as ModelFont;
use read_fonts::tables::math::{MathConstant, MathConstants};
use read_fonts::types::{F48Dot16, NameId};
use serde::{Deserialize, Serialize};
use skrifa::raw::TableProvider;
use skrifa::raw::tables::cmap::{CmapSubtable, PlatformId};

/// The style of a font face, serialized in kebab-case like the typst
/// `FontStyle`.
#[derive(
  Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum FontStyle {
  #[default]
  Normal,
  Italic,
  Oblique,
}

/// The weight of a font face, serialized transparently like the typst
/// `FontWeight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct FontWeight(pub(crate) u16);

impl FontWeight {
  /// The typst `FontWeight::from_number` equivalent.
  fn from_number(weight: u16) -> Self {
    Self(weight.clamp(100, 900))
  }
}

/// The stretch of a font face, serialized transparently like the typst
/// `FontStretch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct FontStretch(pub(crate) u16);

impl FontStretch {
  /// The typst `FontStretch::from_ratio` equivalent.
  fn from_ratio(ratio: f64) -> Self {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Self((ratio.clamp(0.5, 2.0) * 1000.0) as u16)
  }
}

/// The style, weight and stretch of a font face, serialized like the
/// typst `FontVariant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FontVariant {
  style: FontStyle,
  weight: FontWeight,
  stretch: FontStretch,
}

/// The typst `Coverage` equivalent: a run-length encoding of codepoints,
/// alternating counts of excluded and included codepoints.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Coverage(pub(crate) Vec<u32>);

impl Coverage {
  /// The typst `Coverage::from_vec` equivalent.
  fn from_vec(mut codepoints: Vec<u32>) -> Self {
    codepoints.sort_unstable();
    codepoints.dedup();

    let mut runs = Vec::new();
    let mut next = 0;

    for c in codepoints {
      if let Some(run) = runs.last_mut().filter(|_| c == next) {
        *run += 1;
      } else {
        runs.push(c - next);
        runs.push(1);
      }

      next = c + 1;
    }

    Self(runs)
  }
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct TypstFontInfo {
  family: String,
  variant: FontVariant,
  coverage: Coverage,

  is_monospace: bool,
  is_serif: bool,
  is_variable: bool,
  has_math_table: bool,
}

impl TypstFontInfo {
  pub(crate) fn from_repr(repr: &FontRepr) -> Option<Self> {
    let font = repr.model()?;

    // The typst font exception overrides for the PostScript name.
    let exception = name_string(&font, NameId::POSTSCRIPT_NAME)
      .as_deref()
      .and_then(find_exception);

    // Family: the exception overrides, otherwise name ID 1, deliberately
    // not the typographic family (ID 16), with style suffixes trimmed.
    let family =
      match exception.as_ref().and_then(|exception| exception.family) {
        Some(family) => family.to_string(),
        None => name_string(&font, NameId::FAMILY_NAME)
          .map(|name| typographic_family(&name).to_string())
          .unwrap_or_default(),
      };

    // Style: the exception overrides, otherwise the default attributes
    // with full-name keyword fallbacks.
    let attributes = font.default_attributes();
    let full = name_string(&font, NameId::FULL_NAME)
      .unwrap_or_default()
      .to_lowercase();
    let italic = attributes.style
      == read_fonts::model::attribute::Style::Italic
      || full.contains("italic");
    let oblique = matches!(
      attributes.style,
      read_fonts::model::attribute::Style::Oblique(_)
    ) || full.contains("oblique")
      || full.contains("slanted");
    let style = match (italic, oblique) {
      (false, false) => FontStyle::Normal,
      (true, _) => FontStyle::Italic,
      (_, true) => FontStyle::Oblique,
    };
    let style = exception
      .as_ref()
      .and_then(|exception| exception.style)
      .unwrap_or(style);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let weight = exception
      .as_ref()
      .and_then(|exception| exception.weight)
      .unwrap_or_else(|| {
        FontWeight::from_number(attributes.weight.value().round() as u16)
      });
    let stretch = exception
      .as_ref()
      .and_then(|exception| exception.stretch)
      .unwrap_or_else(|| {
        FontStretch::from_ratio(f64::from(attributes.width.ratio()))
      });
    let variant = FontVariant {
      style,
      weight,
      stretch,
    };

    // Coverage: the union of the codepoints of every unicode cmap
    // subtable, like the typst computation.
    let coverage = {
      let mut codepoints = Vec::new();
      if let Ok(cmap) = repr.font.cmap() {
        let data = cmap.offset_data();
        for record in cmap.encoding_records() {
          let Ok(subtable) = record.subtable(data) else {
            continue;
          };
          // The ttf-parser `CmapSubtable::is_unicode` equivalent: the
          // Unicode platform, Windows BMP, or Windows
          // full-repertoire with a format 12/13 subtable.
          let is_unicode = match record.platform_id() {
            PlatformId::Unicode => true,
            PlatformId::Windows => match record.encoding_id() {
              1 => true,
              10 => matches!(
                subtable,
                CmapSubtable::Format12(_) | CmapSubtable::Format13(_)
              ),
              _ => false,
            },
            _ => false,
          };
          if is_unicode {
            codepoints.extend(subtable_codepoints(&subtable));
          }
        }
      }
      Coverage::from_vec(codepoints)
    };

    Some(Self {
      family,
      variant,
      coverage,
      is_monospace: font.style_metrics().is_fixed_pitch.unwrap_or(false),
      is_serif: font
        .tables()
        .os2()
        .is_ok_and(|os2| matches!(os2.panose_10(), [2, 2..=10, ..])),
      is_variable: !font.axes().is_empty(),
      has_math_table: font.tables().math().is_ok(),
    })
  }
}

/// The English or first name string of the given name id, as the
/// read-fonts model layer resolves it.
fn name_string(font: &ModelFont, name_id: NameId) -> Option<String> {
  font
    .names()
    .get(name_id)
    .and_then(|name| name.english_or_first())
    .map(|localized| localized.name().to_string())
}

/// The codepoints of a cmap subtable, with the ttf-parser
/// `CmapSubtable::codepoints` semantics. The read-fonts iterators apply
/// lookup semantics that diverge for unmapped entries (a format 4
/// segment entry resolving to glyph 0, a zero byte of a format 0 array),
/// so those two formats are read from their raw fields instead. Format
/// 2 has no read-fonts iterator and is skipped: a legacy CJK format,
/// absent from unicode subtables in practice.
fn subtable_codepoints(subtable: &CmapSubtable<'_>) -> Vec<u32> {
  match subtable {
    // Format 0: every code with a non-zero glyph id.
    CmapSubtable::Format0(format) => format
      .glyph_id_array()
      .iter()
      .enumerate()
      .filter_map(|(index, glyph)| {
        if *glyph != 0 {
          u32::try_from(index).ok()
        } else {
          None
        }
      })
      .collect(),
    // Format 4: every codepoint of every segment, whether the segment
    // maps them or not, up to the 0xFFFF sentinel segment that ends
    // the segment list.
    CmapSubtable::Format4(format) => {
      let mut codepoints = Vec::new();
      for (start, end) in format.start_code().iter().zip(format.end_code()) {
        let (start, end) = (start.get(), end.get());
        if start == u16::MAX && end == u16::MAX {
          break;
        }
        codepoints.extend(u32::from(start)..=u32::from(end));
      }
      codepoints
    }
    // The other formats list every codepoint of their ranges and
    // groups, like the read-fonts iterators.
    _ => subtable.iter().map(|(codepoint, _)| codepoint).collect(),
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LineMetrics {
  position: f64,
  thickness: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ScriptMetrics {
  width: f64,
  height: f64,
  horizontal_offset: f64,
  vertical_offset: f64,
}

/// The value of a MATH constant in em units, or as a fraction of 100
/// when marked `percent`.
macro_rules! math_constant {
  ($constants:ident, $to_em:ident, $constant:ident) => {
    $to_em($constants.constant(MathConstant::$constant))
  };
  ($constants:ident, $to_em:ident, $constant:ident, percent) => {
    f64::from($constants.constant(MathConstant::$constant)) / 100.0
  };
}

/// Defines a MATH metrics struct together with its reader: the struct
/// fields are computed by the caller, the `constants` are read from
/// the MATH constants block.
macro_rules! math_metrics {
  (
    $(#[$meta:meta])*
    $vis:vis struct $name:ident {
      $( $special:ident: $ty:ty, )*
    }

    constants {
      $( $field:ident => $constant:ident $($unit:ident)?, )*
    }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Clone, Serialize, Deserialize)]
    $vis struct $name {
      $( $special: $ty, )*
      $( $field: f64, )*
    }

    impl $name {
      fn from_constants(
        constants: &MathConstants<'_>,
        units_per_em: f64,
        $( $special: $ty, )*
      ) -> Self {
        let to_em = |value: i32| f64::from(value) / units_per_em;
        Self {
          $( $special, )*
          $(
            $field: math_constant!(
              constants, to_em, $constant $(, $unit)?
            ),
          )*
        }
      }
    }
  };
}

math_metrics! {
  /// The metrics from the MATH table of the font, if present. All
  /// non-percentage quantities are in em units.
  pub(crate) struct MathMetrics {
    // Not from the OpenType MATH spec: the advance of the space glyph.
    space_width: f64,
    // A different constant is read for Cambria Math and fonts with
    // the swapped min heights quirk; computed in `from_font`.
    display_operator_min_height: f64,
    script_percent_scale_down: i32,
    script_script_percent_scale_down: i32,
  }

  constants {
    math_leading => MathLeading,
    axis_height => AxisHeight,
    accent_base_height => AccentBaseHeight,
    flattened_accent_base_height => FlattenedAccentBaseHeight,
    subscript_shift_down => SubscriptShiftDown,
    subscript_top_max => SubscriptTopMax,
    subscript_baseline_drop_min => SubscriptBaselineDropMin,
    superscript_shift_up => SuperscriptShiftUp,
    superscript_shift_up_cramped => SuperscriptShiftUpCramped,
    superscript_bottom_min => SuperscriptBottomMin,
    superscript_baseline_drop_max => SuperscriptBaselineDropMax,
    sub_superscript_gap_min => SubSuperscriptGapMin,
    superscript_bottom_max_with_subscript => SuperscriptBottomMaxWithSubscript,
    space_after_script => SpaceAfterScript,
    upper_limit_gap_min => UpperLimitGapMin,
    upper_limit_baseline_rise_min => UpperLimitBaselineRiseMin,
    lower_limit_gap_min => LowerLimitGapMin,
    lower_limit_baseline_drop_min => LowerLimitBaselineDropMin,
    stack_top_shift_up => StackTopShiftUp,
    stack_top_display_style_shift_up => StackTopDisplayStyleShiftUp,
    stack_bottom_shift_down => StackBottomShiftDown,
    stack_bottom_display_style_shift_down => StackBottomDisplayStyleShiftDown,
    stack_gap_min => StackGapMin,
    stack_display_style_gap_min => StackDisplayStyleGapMin,
    stretch_stack_top_shift_up => StretchStackTopShiftUp,
    stretch_stack_bottom_shift_down => StretchStackBottomShiftDown,
    stretch_stack_gap_above_min => StretchStackGapAboveMin,
    stretch_stack_gap_below_min => StretchStackGapBelowMin,
    radical_vertical_gap => RadicalVerticalGap,
    radical_display_style_vertical_gap => RadicalDisplayStyleVerticalGap,
    radical_rule_thickness => RadicalRuleThickness,
    radical_extra_ascender => RadicalExtraAscender,
    radical_kern_before_degree => RadicalKernBeforeDegree,
    radical_kern_after_degree => RadicalKernAfterDegree,
    radical_degree_bottom_raise_percent => RadicalDegreeBottomRaisePercent percent,
  }
}

impl MathMetrics {
  /// Reads the constants block of the MATH table, ignoring device
  /// tables. `None` without a MATH table or without a constants block.
  fn from_font(font: &ModelFont, units_per_em: f64) -> Option<Self> {
    let math = font.tables().math().ok()?;
    let constants = math.math_constants().ok()?;
    let to_em = |value: i32| f64::from(value) / units_per_em;

    // The typst special case for Cambria Math.
    let is_cambria_math = name_string(font, NameId::POSTSCRIPT_NAME)
      .as_deref()
      == Some("CambriaMath");

    let display_operator_min_height =
      to_em(if math.has_swapped_min_heights() || is_cambria_math {
        constants.constant(MathConstant::DelimitedSubFormulaMinHeight)
      } else {
        constants.constant(MathConstant::DisplayOperatorMinHeight)
      });

    // The typst fallback for a missing space advance is
    // `typst_library::math::THICK` (5/18 em).
    let space_width =
      font
        .charmap()
        .map_unicode(' ')
        .map_or(5.0 / 18.0, |glyph_id| {
          let advance = f64::from(font.glyph_metrics().h_advance(glyph_id));
          advance / units_per_em
        });

    Some(Self::from_constants(
      &constants,
      units_per_em,
      space_width,
      display_operator_min_height,
      constants.constant(MathConstant::ScriptPercentScaleDown),
      constants.constant(MathConstant::ScriptScriptPercentScaleDown),
    ))
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct TypstFontMetrics {
  units_per_em: f64,
  // all quantities below are in em
  ascender: f64,
  descender: f64,
  cap_height: f64,
  x_height: f64,

  strikethrough: LineMetrics,
  overline: LineMetrics,
  underline: LineMetrics,
  subscript: Option<ScriptMetrics>,
  superscript: Option<ScriptMetrics>,
  math: Option<MathMetrics>,
}

/// Font-unit accessors over the em fields of `TypstFontMetrics`.
macro_rules! em_accessors {
  ($($name:ident),* $(,)?) => {
    $(
      #[allow(dead_code)]
      pub(super) fn $name(&self) -> f64 {
        self.units_per_em * self.$name
      }
    )*
  };
}

impl TypstFontMetrics {
  em_accessors![ascender, descender, cap_height, x_height];
}

impl TypstFontMetrics {
  /// A 1:1 port of the typst-library `FontMetrics::from_ttf`, computed
  /// from the read-fonts model tables instead of a ttf-parser face.
  pub(crate) fn from_repr(repr: &FontRepr) -> Option<Self> {
    let font = repr.model()?;
    let metrics = font.metrics();
    let style_metrics = font.style_metrics();
    let units_per_em = f64::from(metrics.units_per_em);
    let to_em = |value: F48Dot16| value.to_f64() / units_per_em;

    let line = metrics.typo_line.or(metrics.hhea_line);
    let ascender = line.map_or(0.0, |line| to_em(line.ascender));
    let descender = line.map_or(0.0, |line| to_em(line.descender));

    let cap_height = metrics
      .cap_height
      .filter(|&height| height > F48Dot16::ZERO)
      .map_or(ascender, to_em);
    let x_height = metrics
      .x_height
      .filter(|&height| height > F48Dot16::ZERO)
      .map_or(ascender, to_em);

    let strikeout = style_metrics.strike_through;
    let underline = style_metrics.underline;

    let strikethrough = LineMetrics {
      position: strikeout
        .map_or(0.25, |decoration| to_em(decoration.position)),
      thickness: strikeout
        .or(underline)
        .map_or(0.06, |decoration| to_em(decoration.thickness)),
    };

    let underline = LineMetrics {
      position: underline
        .map_or(-0.2, |decoration| to_em(decoration.position)),
      thickness: underline
        .or(strikeout)
        .map_or(0.06, |decoration| to_em(decoration.thickness)),
    };

    let overline = LineMetrics {
      position: cap_height + 0.1,
      thickness: underline.thickness,
    };

    let script = |metrics: read_fonts::model::metrics::ScriptMetrics,
                  sign: f64| {
      ScriptMetrics {
        width: to_em(metrics.x_size),
        height: to_em(metrics.y_size),
        horizontal_offset: to_em(metrics.x_offset),
        vertical_offset: sign * to_em(metrics.y_offset),
      }
    };

    let subscript =
      style_metrics.subscript.map(|metrics| script(metrics, -1.0));
    let superscript = style_metrics
      .superscript
      .map(|metrics| script(metrics, 1.0));

    Some(Self {
      units_per_em,
      ascender,
      descender,
      cap_height,
      x_height,
      strikethrough,
      overline,
      underline,
      subscript,
      superscript,
      math: MathMetrics::from_font(&font, units_per_em),
    })
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct TypstFontIntrospection {
  info: TypstFontInfo,
  metrics: TypstFontMetrics,
}

impl TypstFontIntrospection {
  pub(crate) fn from_repr(repr: &FontRepr) -> Option<Self> {
    Some(TypstFontIntrospection {
      info: TypstFontInfo::from_repr(repr)?,
      metrics: TypstFontMetrics::from_repr(repr)?,
    })
  }
}

/// check if our info agree with `typst-library`'s.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
  use super::*;
  use typst_library::layout::Ratio;
  use typst_library::text::{
    FontFlags, FontInfo as TypstLibraryFontInfo, FontStretch,
    FontStyle as TypstStyle,
  };

  /// The typst-embedded fonts (the same set typst itself is tested
  /// against), the Google Noto CJK font downloaded by the `zh` feature
  /// of `noto-fonts-dl`, plus the local `fonts/` directory when present,
  /// for coverage beyond the embedded set.
  fn test_fonts() -> Vec<(String, Vec<u8>)> {
    let mut fonts = typst_assets::fonts()
      .enumerate()
      .map(|(index, data)| (format!("typst-assets {index}"), data.to_vec()))
      .collect::<Vec<_>>();
    for (name, data) in noto_fonts_dl::load_fonts() {
      fonts.push((format!("noto-dl {name}"), data.clone()));
    }

    let local =
      std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts");
    if let Ok(entries) = std::fs::read_dir(&local) {
      for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(data) = std::fs::read(&path)
          && !data.is_empty()
          && let Some(name) = path.file_name().and_then(|name| name.to_str())
        {
          fonts.push((name.to_string(), data));
        }
      }
    }
    fonts
  }

  /// The codepoint list encoded by a run-length `coverage`.
  fn coverage_codepoints(runs: &[u32]) -> Vec<u32> {
    let mut codepoints = Vec::new();
    let mut inside = false;
    let mut cursor = 0;
    for &run in runs {
      if inside {
        codepoints.extend(cursor..cursor + run);
      }
      cursor += run;
      inside = !inside;
    }
    codepoints
  }

  #[test]
  fn font_info_matches_typst_library() {
    let mut faces = 0;
    let mut failures = Vec::new();
    for (name, data) in test_fonts() {
      let data: &'static [u8] = Box::leak(data.into_boxed_slice());
      for (index, expected) in TypstLibraryFontInfo::iter(data).enumerate() {
        let repr = FontRepr::new(data, u32::try_from(index).unwrap())
          .unwrap_or_else(|| panic!("{name}: face {index} failed to parse"));
        let Some(ours) = TypstFontInfo::from_repr(&repr) else {
          failures.push(format!("{name} face {index}: no info"));
          continue;
        };
        faces += 1;

        let face = format!("{name} face {index}");
        let mut report = Vec::new();
        if ours.family != expected.family {
          report.push(format!(
            "family ours {:?} vs expected {:?}",
            ours.family, expected.family
          ));
        }

        let style = match expected.variant.style {
          TypstStyle::Normal => FontStyle::Normal,
          TypstStyle::Italic => FontStyle::Italic,
          TypstStyle::Oblique => FontStyle::Oblique,
        };
        if ours.variant.style != style {
          report.push(format!(
            "style ours {:?} vs expected {:?}",
            ours.variant.style, expected.variant.style
          ));
        }
        if ours.variant.weight.0 != expected.variant.weight.to_number() {
          report.push(format!(
            "weight ours {} vs expected {}",
            ours.variant.weight.0,
            expected.variant.weight.to_number()
          ));
        }
        // `FontStretch` exposes no number accessor: compare through the
        // ratio it is defined as, inner value = ratio x 1000.
        let stretch = FontStretch::from_ratio(Ratio::new(
          f64::from(ours.variant.stretch.0) / 1000.0,
        ));
        if expected.variant.stretch != stretch {
          report.push(format!(
            "stretch ours {} vs expected {}",
            ours.variant.stretch.0,
            expected.variant.stretch.to_ratio().get() * 1000.0
          ));
        }

        let flags = expected.flags;
        let flag_reports = [
          (
            ours.is_monospace,
            flags.contains(FontFlags::MONOSPACE),
            "is_monospace",
          ),
          (ours.is_serif, flags.contains(FontFlags::SERIF), "is_serif"),
          (
            ours.is_variable,
            flags.contains(FontFlags::VARIABLE),
            "is_variable",
          ),
          (
            ours.has_math_table,
            flags.contains(FontFlags::MATH),
            "has_math_table",
          ),
        ];
        for (ours, expected, flag) in flag_reports {
          if ours != expected {
            report.push(format!("{flag} ours {ours} vs expected {expected}"));
          }
        }

        let our_coverage = coverage_codepoints(&ours.coverage.0);
        let expected_coverage = expected.coverage.iter().collect::<Vec<_>>();
        if our_coverage != expected_coverage {
          report.push(coverage_report(&our_coverage, &expected_coverage));
        }

        if !report.is_empty() {
          failures.push(format!("{face}: {}", report.join("; ")));
        }
      }
    }
    assert!(faces > 0, "no test fonts found");
    assert!(
      failures.is_empty(),
      "{} of {faces} faces diverge from typst-library:\n{}",
      failures.len(),
      failures.join("\n")
    );
  }

  /// Describes the first difference between two codepoint lists and its
  /// neighborhood: a full dump of a coverage list is unreadable.
  fn coverage_report(ours: &[u32], expected: &[u32]) -> String {
    let head = format!(
      "coverage lengths ours {} vs expected {}",
      ours.len(),
      expected.len()
    );
    let diff =
      ours
        .iter()
        .zip(expected)
        .enumerate()
        .find_map(|(index, (a, b))| {
          (a != b).then(|| {
            let window = |v: &[u32]| -> String {
              let lo = index.saturating_sub(3);
              let hi = (index + 4).min(v.len());
              format!("{:?}", &v[lo..hi])
            };
            format!(
              ", first diff at index {index}: ours {a} vs expected {b}, \
             ours around {} vs expected around {}",
              window(ours),
              window(expected)
            )
          })
        });
    diff.map_or(head.clone(), |diff| head + &diff)
  }
}

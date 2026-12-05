mod encoding;
mod language;

use crate::melt::repr::FontRepr;
use encoding::{MacintoshEncoding, PlatformEncoding};
use language::MacintoshLanguage;
use serde::{Deserialize, Serialize};
use skrifa::raw::tables::name::NameRecord;
use skrifa::raw::{FontData, TableProvider};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FontName {
  name: Option<String>,
  language: Option<String>,
  platform_encoding: PlatformEncoding,
}

impl FontName {
  /// The ttf-parser `Name::to_string` equivalent: only names with a
  /// Unicode encoding are decoded, stored as UTF-16BE.
  fn decode_unicode(
    platform_id: u16,
    encoding_id: u16,
    coded: &[u8],
  ) -> Option<String> {
    /// <https://docs.microsoft.com/en-us/typography/opentype/spec/name#windows-encoding-ids>
    const WINDOWS_SYMBOL_ENCODING_ID: u16 = 0;
    const WINDOWS_UNICODE_BMP_ENCODING_ID: u16 = 1;
    const WINDOWS_UNICODE_FULL_ENCODING_ID: u16 = 10;

    let is_unicode = platform_id == 0
      || (platform_id == 3
        && matches!(
          encoding_id,
          WINDOWS_SYMBOL_ENCODING_ID
            | WINDOWS_UNICODE_BMP_ENCODING_ID
            | WINDOWS_UNICODE_FULL_ENCODING_ID
        ));
    if !is_unicode {
      return None;
    }

    let units = coded
      .as_chunks::<2>()
      .0
      .iter()
      .map(|pair| u16::from_be_bytes(*pair))
      .collect::<Vec<_>>();
    String::from_utf16(&units).ok()
  }

  fn from_record(record: &NameRecord, string_data: FontData<'_>) -> Self {
    let platform_id = record.platform_id();
    let platform_encoding =
      PlatformEncoding::from_indices(platform_id, record.encoding_id());
    let language = match platform_encoding {
      PlatformEncoding::Windows(_) => {
        language::windows_language(record.language_id()).map(String::from)
      }
      PlatformEncoding::Macintosh(_) => {
        MacintoshLanguage::from_index(record.language_id())
          .map(|lang| lang.to_string())
      }
      _ => None,
    };
    let coded = record.string_offset().to_u32() as usize;
    let coded = string_data
      .as_bytes()
      .get(coded..coded + record.length() as usize);
    let name = coded
      .and_then(|coded| {
        Self::decode_unicode(platform_id, record.encoding_id(), coded)
      })
      .or(match platform_encoding {
        PlatformEncoding::Macintosh(MacintoshEncoding::Roman) => {
          Some(Self::decode_macos_roman(coded.unwrap_or(&[])))
        }
        _ => None,
      });
    FontName {
      name,
      language,
      platform_encoding,
    }
  }

  fn decode_macos_roman(coded: &[u8]) -> String {
    /// - from: <https://en.wikipedia.org/wiki/Mac_OS_Roman>
    /// - see also: typst source code
    /// - note: \u{a0} = nbsp
    /// - note: \u{f8ff} = solid apple logo
    const TABLE: [char; 128] = [
      'Ä', 'Å', 'Ç', 'É', 'Ñ', 'Ö', 'Ü', 'á', 'à', 'â', 'ä', 'ã', 'å', 'ç',
      'é', 'è', 'ê', 'ë', 'í', 'ì', 'î', 'ï', 'ñ', 'ó', 'ò', 'ô', 'ö', 'õ',
      'ú', 'ù', 'û', 'ü', '†', '°', '¢', '£', '§', '•', '¶', 'ß', '®', '©',
      '™', '´', '¨', '≠', 'Æ', 'Ø', '∞', '±', '≤', '≥', '¥', 'µ', '∂', '∑',
      '∏', 'π', '∫', 'ª', 'º', 'Ω', 'æ', 'ø', '¿', '¡', '¬', '√', 'ƒ', '≈',
      '∆', '«', '»', '…', '\u{a0}', 'À', 'Ã', 'Õ', 'Œ', 'œ', '–', '—', '“',
      '”', '‘', '’', '÷', '◊', 'ÿ', 'Ÿ', '⁄', '€', '‹', '›', 'ﬁ', 'ﬂ', '‡',
      '·', '‚', '„', '‰', 'Â', 'Ê', 'Á', 'Ë', 'È', 'Í', 'Î', 'Ï', 'Ì', 'Ó',
      'Ô', '\u{f8ff}', 'Ò', 'Ú', 'Û', 'Ù', 'ı', 'ˆ', '˜', '¯', '˘', '˙', '˚',
      '¸', '˝', '˛', 'ˇ',
    ];

    coded
      .iter()
      .copied()
      .map(|code| match code {
        0..128 => code as char,
        _ => TABLE[(code - 128) as usize],
      })
      .collect()
  }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct FontNameVec(Vec<FontName>);

impl FontNameVec {
  fn from_name_records(
    records: &[NameRecord],
    string_data: FontData<'_>,
    name_id: u16,
  ) -> Self {
    let name_vec: Vec<FontName> = records
      .iter()
      .filter(|record| record.name_id().to_u16() == name_id)
      .map(|record| FontName::from_record(record, string_data))
      .collect();
    FontNameVec(name_vec)
  }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct FontNames {
  copyright_notice: FontNameVec,
  family: FontNameVec,
  subfamily: FontNameVec,
  unique_id: FontNameVec,
  full_name: FontNameVec,
  version: FontNameVec,
  post_script_name: FontNameVec,
  trademark: FontNameVec,
  manufacturer: FontNameVec,
  designer: FontNameVec,
  description: FontNameVec,
  vendor_url: FontNameVec,
  designer_url: FontNameVec,
  license: FontNameVec,
  license_url: FontNameVec,
  typographic_family: FontNameVec,
  typographic_subfamily: FontNameVec,
  compatible_full: FontNameVec,
  sample_text: FontNameVec,
  post_script_cid: FontNameVec,
  wws_family: FontNameVec,
  wws_subfamily: FontNameVec,
  light_background_palette: FontNameVec,
  dark_background_palette: FontNameVec,
  variations_post_script_name_prefix: FontNameVec,
}
macro_rules! setters {
  ($($id:ident => $key:expr), * $(,)?) => {
    $(fn $id(
        self: &mut Self,
        value: $crate::melt::tables::names::FontNameVec
      ) -> &mut Self {
        self.$id = value;
        self
    })*
  };
}
impl FontNames {
  setters![
    copyright_notice => COPYRIGHT_NOTICE,
    family => FAMILY,
    subfamily => SUBFAMILY,
    unique_id => UNIQUE_ID,
    full_name => FULL_NAME,
    version => VERSION,
    post_script_name => POST_SCRIPT_NAME,
    trademark => TRADEMARK,
    manufacturer => MANUFACTURER,
    designer => DESIGNER,
    description => DESCRIPTION,
    vendor_url => VENDOR_URL,
    designer_url => DESIGNER_URL,
    license => LICENSE,
    license_url => LICENSE_URL,
    typographic_family => TYPOGRAPHIC_FAMILY,
    typographic_subfamily => TYPOGRAPHIC_SUBFAMILY,
    compatible_full => COMPATIBLE_FULL,
    sample_text => SAMPLE_TEXT,
    post_script_cid => POST_SCRIPT_CID,
    wws_family => WWS_FAMILY,
    wws_subfamily => WWS_SUBFAMILY,
    light_background_palette => LIGHT_BACKGROUND_PALETTE,
    dark_background_palette => DARK_BACKGROUND_PALETTE,
    variations_post_script_name_prefix => VARIATIONS_POST_SCRIPT_NAME_PREFIX,
  ];

  #[allow(clippy::wildcard_imports)]
  pub(crate) fn from_repr(repr: &FontRepr) -> Self {
    use crate::melt::tables::names::name_id::*;
    let name = repr.font.name().ok();
    let (records, string_data) = match name {
      Some(name) => (name.name_record(), name.string_data()),
      None => (&[] as &[NameRecord], FontData::new(&[])),
    };

    macro_rules! make_font_names {
      ($fonts:ident, $($id:ident => $key:expr), * $(,)?) => {
        $fonts $(.$id(
          $crate::melt::tables::names::FontNameVec::from_name_records(
            records,
            string_data,
            $key,
          )
        ))*;
      };
    }
    let mut fonts = FontNames::default();
    make_font_names![
      fonts,
      copyright_notice => COPYRIGHT_NOTICE,
      family => FAMILY,
      subfamily => SUBFAMILY,
      unique_id => UNIQUE_ID,
      full_name => FULL_NAME,
      version => VERSION,
      post_script_name => POST_SCRIPT_NAME,
      trademark => TRADEMARK,
      manufacturer => MANUFACTURER,
      designer => DESIGNER,
      description => DESCRIPTION,
      vendor_url => VENDOR_URL,
      designer_url => DESIGNER_URL,
      license => LICENSE,
      license_url => LICENSE_URL,
      typographic_family => TYPOGRAPHIC_FAMILY,
      typographic_subfamily => TYPOGRAPHIC_SUBFAMILY,
      compatible_full => COMPATIBLE_FULL,
      sample_text => SAMPLE_TEXT,
      post_script_cid => POST_SCRIPT_CID,
      wws_family => WWS_FAMILY,
      wws_subfamily => WWS_SUBFAMILY,
      light_background_palette => LIGHT_BACKGROUND_PALETTE,
      dark_background_palette => DARK_BACKGROUND_PALETTE,
      variations_post_script_name_prefix => VARIATIONS_POST_SCRIPT_NAME_PREFIX,
    ];
    fonts
  }
}

pub(crate) mod name_id {
  /// The [name IDs](https://learn.microsoft.com/en-us/typography/opentype/spec/name#name-ids)
  /// used by the name table, mirroring the ttf-parser `name_id` module.
  pub const COPYRIGHT_NOTICE: u16 = 0;
  pub const FAMILY: u16 = 1;
  pub const SUBFAMILY: u16 = 2;
  pub const UNIQUE_ID: u16 = 3;
  pub const FULL_NAME: u16 = 4;
  pub const VERSION: u16 = 5;
  pub const POST_SCRIPT_NAME: u16 = 6;
  pub const TRADEMARK: u16 = 7;
  pub const MANUFACTURER: u16 = 8;
  pub const DESIGNER: u16 = 9;
  pub const DESCRIPTION: u16 = 10;
  pub const VENDOR_URL: u16 = 11;
  pub const DESIGNER_URL: u16 = 12;
  pub const LICENSE: u16 = 13;
  pub const LICENSE_URL: u16 = 14;
  pub const TYPOGRAPHIC_FAMILY: u16 = 16;
  pub const TYPOGRAPHIC_SUBFAMILY: u16 = 17;
  pub const COMPATIBLE_FULL: u16 = 18;
  pub const SAMPLE_TEXT: u16 = 19;
  pub const POST_SCRIPT_CID: u16 = 20;
  pub const WWS_FAMILY: u16 = 21;
  pub const WWS_SUBFAMILY: u16 = 22;
  pub const LIGHT_BACKGROUND_PALETTE: u16 = 23;
  pub const DARK_BACKGROUND_PALETTE: u16 = 24;
  pub const VARIATIONS_POST_SCRIPT_NAME_PREFIX: u16 = 25;
}

const SEPARATORS: [char; 3] = [' ', '-', '_'];
const MODIFIERS: [&str; 10] = [
  "extra", "ext", "ex", "x", "semi", "sem", "sm", "demi", "dem", "ultra",
];
const SUFFIXES: [&str; 32] = [
  "normal",
  "italic",
  "oblique",
  "slanted",
  "thin",
  "th",
  "hairline",
  "light",
  "lt",
  "regular",
  "medium",
  "med",
  "md",
  "bold",
  "bd",
  "demi",
  "extb",
  "black",
  "blk",
  "bk",
  "heavy",
  "narrow",
  "condensed",
  "cond",
  "cn",
  "cd",
  "compressed",
  "expanded",
  "exp",
  "vf",
  "var",
  "variable",
];

/// The typst `typographic_family` equivalent: trims style suffixes,
/// separators and modifiers from a family name (case-insensitive
/// matching, the original casing of the retained prefix is preserved).
pub(crate) fn typographic_family(family: &str) -> &str {
  let trimmed_input = family.trim().trim_start_matches('.');

  // Lowercased for case-insensitive matching; ASCII lowering preserves
  // the length, so the result can be sliced from the original string.
  let lowered = trimmed_input.to_lowercase();
  let mut trimmed = lowered.as_str();
  let mut len = usize::MAX;

  while trimmed.len() < len {
    len = trimmed.len();

    // Trim style suffixes.
    let mut shortened = false;
    while let Some(suffix) = SUFFIXES.iter().find(|&s| trimmed.ends_with(s)) {
      trimmed = &trimmed[..trimmed.len() - suffix.len()];
      shortened = true;
    }

    if !shortened {
      break;
    }

    // Trim a separator after the suffixes.
    if let Some(char) = trimmed.chars().last()
      && SEPARATORS.contains(&char)
    {
      trimmed = &trimmed[..trimmed.len() - char.len_utf8()];
    }

    // Trim a modifier, but only if it is separated from the preceding
    // text to prevent false positives.
    if let Some(modifier) = MODIFIERS.iter().find(|&m| trimmed.ends_with(m))
      && let Some(char) =
        trimmed[..trimmed.len() - modifier.len()].chars().last()
      && SEPARATORS.contains(&char)
    {
      trimmed = &trimmed[..trimmed.len() - char.len_utf8() - modifier.len()];
    }
  }

  trimmed_input.get(..trimmed.len()).unwrap_or(trimmed_input)
}

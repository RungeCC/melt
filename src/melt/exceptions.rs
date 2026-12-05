//! The typst font exception table: fonts whose computed family,
//! style, weight or stretch would be wrong, keyed by PostScript name.
//!
//! Ported verbatim from typst-library (exceptions.rs) so that the
//! computed font information matches the typst engine; the table body
//! is kept identical to upstream for future syncing.

use super::typst::{FontStretch, FontStyle, FontWeight};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Exception {
  pub(crate) family: Option<&'static str>,
  pub(crate) style: Option<FontStyle>,
  pub(crate) weight: Option<FontWeight>,
  pub(crate) stretch: Option<FontStretch>,
}

impl Exception {
  const fn new() -> Self {
    Self {
      family: None,
      style: None,
      weight: None,
      stretch: None,
    }
  }

  const fn family(self, family: &'static str) -> Self {
    Self {
      family: Some(family),
      ..self
    }
  }

  const fn style(self, style: FontStyle) -> Self {
    Self {
      style: Some(style),
      ..self
    }
  }

  const fn weight(self, weight: u16) -> Self {
    Self {
      weight: Some(FontWeight(weight)),
      ..self
    }
  }

  const fn stretch(self, stretch: u16) -> Self {
    Self {
      stretch: Some(FontStretch(stretch)),
      ..self
    }
  }
}

const EXCEPTION: Exception = Exception::new();

macro_rules! exceptions {
  ($($name:literal => $exception:expr,)* $(,)?) => {
    &[$(($name, $exception)),*]
  };
}

/// Keyed by PostScript name.
static EXCEPTION_TABLE: &[(&str, Exception)] = exceptions! {
  // The old version of Arial-Black, published by Microsoft in 1996 in their
  // "core fonts for the web" project, has a wrong weight of 400. See
  // https://corefonts.sourceforge.net/.
  "Arial-Black" => EXCEPTION.weight(900),

  // Archivo Narrow is different from Archivo and Archivo Black. Since Archivo
  // Black seems identical to Archivo weight 900, only differentiate between
  // Archivo and Archivo Narrow.
  "ArchivoNarrow-Regular" => EXCEPTION.family("Archivo Narrow"),
  "ArchivoNarrow-Italic" => EXCEPTION.family("Archivo Narrow"),
  "ArchivoNarrow-Bold" => EXCEPTION.family("Archivo Narrow"),
  "ArchivoNarrow-BoldItalic" => EXCEPTION.family("Archivo Narrow"),

  // Fandol fonts designed for Chinese typesetting.
  // See https://ctan.org/tex-archive/fonts/fandol/.
  "FandolHei-Bold" => EXCEPTION.weight(700),
  "FandolSong-Bold" => EXCEPTION.weight(700),

  // IBM Plex
  "IBMPlexMono-Medm" => EXCEPTION.family("IBM Plex Mono"),
  "IBMPlexMono-MedmItalic" => EXCEPTION.family("IBM Plex Mono"),
  "IBMPlexMono-SmBld" => EXCEPTION.family("IBM Plex Mono"),
  "IBMPlexMono-SmBldItalic" => EXCEPTION.family("IBM Plex Mono"),
  "IBMPlexMono-Text" => EXCEPTION.family("IBM Plex Mono"),
  "IBMPlexMono-TextItalic" => EXCEPTION.family("IBM Plex Mono"),
  "IBMPlexSans-Medm" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSans-MedmItalic" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSans-SmBld" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSans-SmBldItalic" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSans-Text" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSans-TextItalic" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSansArabic-Medium" => EXCEPTION.family("IBM Plex Sans Arabic"),
  "IBMPlexSansArabic-SemiBold" => EXCEPTION.family("IBM Plex Sans Arabic"),
  "IBMPlexSansArabic-Text" => EXCEPTION.family("IBM Plex Sans Arabic"),
  "IBMPlexSansCond-Medm" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSansCond-MedmItalic" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSansCond-SmBld" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSansCond-SmBldItalic" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSansCond-Text" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSansCond-TextItalic" => EXCEPTION.family("IBM Plex Sans"),
  "IBMPlexSansDevanagari-Medm" => EXCEPTION.family("IBM Plex Sans Devanagari"),
  "IBMPlexSansDevanagari-SmBld" => EXCEPTION.family("IBM Plex Sans Devanagari"),
  "IBMPlexSansDevanagari-Text" => EXCEPTION.family("IBM Plex Sans Devanagari"),
  "IBMPlexSansHebrew-Medm" => EXCEPTION.family("IBM Plex Sans Hebrew"),
  "IBMPlexSansHebrew-SmBld" => EXCEPTION.family("IBM Plex Sans Hebrew"),
  "IBMPlexSansHebrew-Text" => EXCEPTION.family("IBM Plex Sans Hebrew"),
  "IBMPlexSansJP-Medm" => EXCEPTION.family("IBM Plex Sans JP"),
  "IBMPlexSansJP-SmBld" => EXCEPTION.family("IBM Plex Sans JP"),
  "IBMPlexSansJP-Text" => EXCEPTION.family("IBM Plex Sans JP"),
  "IBMPlexSansKR-Medm" => EXCEPTION.family("IBM Plex Sans KR"),
  "IBMPlexSansKR-SmBld" => EXCEPTION.family("IBM Plex Sans KR"),
  "IBMPlexSansKR-Text" => EXCEPTION.family("IBM Plex Sans KR"),
  "IBMPlexSansSC-Medm" => EXCEPTION.family("IBM Plex Sans SC"),
  "IBMPlexSansSC-SmBld" => EXCEPTION.family("IBM Plex Sans SC"),
  "IBMPlexSansSC-Text" => EXCEPTION.family("IBM Plex Sans SC"),
  "IBMPlexSansTC-Medm" => EXCEPTION.family("IBM Plex Sans TC"),
  "IBMPlexSansTC-SmBld" => EXCEPTION.family("IBM Plex Sans TC"),
  "IBMPlexSansTC-Text" => EXCEPTION.family("IBM Plex Sans TC"),
  "IBMPlexSansThai-Medm" => EXCEPTION.family("IBM Plex Sans Thai"),
  "IBMPlexSansThai-SmBld" => EXCEPTION.family("IBM Plex Sans Thai"),
  "IBMPlexSansThai-Text" => EXCEPTION.family("IBM Plex Sans Thai"),
  "IBMPlexSansThaiLooped-Medm" => EXCEPTION.family("IBM Plex Sans Thai Looped"),
  "IBMPlexSansThaiLooped-SmBld" => EXCEPTION.family("IBM Plex Sans Thai Looped"),
  "IBMPlexSansThaiLooped-Text" => EXCEPTION.family("IBM Plex Sans Thai Looped"),
  "IBMPlexSerif-Medium" => EXCEPTION.family("IBM Plex Serif"),
  "IBMPlexSerif-MediumItalic" => EXCEPTION.family("IBM Plex Serif"),
  "IBMPlexSerif-SemiBold" => EXCEPTION.family("IBM Plex Serif"),
  "IBMPlexSerif-SemiBoldItalic" => EXCEPTION.family("IBM Plex Serif"),
  "IBMPlexSerif-Text" => EXCEPTION.family("IBM Plex Serif"),
  "IBMPlexSerif-TextItalic" => EXCEPTION.family("IBM Plex Serif"),

  // KpMath
  "KpMath-Sans" => EXCEPTION.family("KpMath Sans"),
  "KpMath-SansBold" => EXCEPTION.family("KpMath Sans"),

  // Latin Modern
  "LMMono8-Regular" => EXCEPTION.family("Latin Modern Mono 8"),
  "LMMono9-Regular" => EXCEPTION.family("Latin Modern Mono 9"),
  "LMMono12-Regular" => EXCEPTION.family("Latin Modern Mono 12"),
  "LMMonoLt10-BoldOblique" => EXCEPTION.style(FontStyle::Oblique),
  "LMMonoLt10-Regular" => EXCEPTION.weight(300),
  "LMMonoLt10-Oblique" => EXCEPTION.weight(300).style(FontStyle::Oblique),
  "LMMonoLtCond10-Regular" => EXCEPTION.weight(300).stretch(666),
  "LMMonoLtCond10-Oblique" => EXCEPTION.weight(300).style(FontStyle::Oblique).stretch(666),
  "LMMonoPropLt10-Regular" => EXCEPTION.weight(300),
  "LMMonoPropLt10-Oblique" => EXCEPTION.weight(300),
  "LMRoman5-Regular" => EXCEPTION.family("Latin Modern Roman 5"),
  "LMRoman6-Regular" => EXCEPTION.family("Latin Modern Roman 6"),
  "LMRoman7-Regular" => EXCEPTION.family("Latin Modern Roman 7"),
  "LMRoman8-Regular" => EXCEPTION.family("Latin Modern Roman 8"),
  "LMRoman9-Regular" => EXCEPTION.family("Latin Modern Roman 9"),
  "LMRoman12-Regular" => EXCEPTION.family("Latin Modern Roman 12"),
  "LMRoman17-Regular" => EXCEPTION.family("Latin Modern Roman 17"),
  "LMRoman7-Italic" => EXCEPTION.family("Latin Modern Roman 7"),
  "LMRoman8-Italic" => EXCEPTION.family("Latin Modern Roman 8"),
  "LMRoman9-Italic" => EXCEPTION.family("Latin Modern Roman 9"),
  "LMRoman12-Italic" => EXCEPTION.family("Latin Modern Roman 12"),
  "LMRoman5-Bold" => EXCEPTION.family("Latin Modern Roman 5"),
  "LMRoman6-Bold" => EXCEPTION.family("Latin Modern Roman 6"),
  "LMRoman7-Bold" => EXCEPTION.family("Latin Modern Roman 7"),
  "LMRoman8-Bold" => EXCEPTION.family("Latin Modern Roman 8"),
  "LMRoman9-Bold" => EXCEPTION.family("Latin Modern Roman 9"),
  "LMRoman12-Bold" => EXCEPTION.family("Latin Modern Roman 12"),
  "LMRomanSlant8-Regular" => EXCEPTION.family("Latin Modern Roman 8"),
  "LMRomanSlant9-Regular" => EXCEPTION.family("Latin Modern Roman 9"),
  "LMRomanSlant12-Regular" => EXCEPTION.family("Latin Modern Roman 12"),
  "LMRomanSlant17-Regular" => EXCEPTION.family("Latin Modern Roman 17"),
  "LMSans8-Regular" => EXCEPTION.family("Latin Modern Sans 8"),
  "LMSans9-Regular" => EXCEPTION.family("Latin Modern Sans 9"),
  "LMSans12-Regular" => EXCEPTION.family("Latin Modern Sans 12"),
  "LMSans17-Regular" => EXCEPTION.family("Latin Modern Sans 17"),
  "LMSans8-Oblique" => EXCEPTION.family("Latin Modern Sans 8"),
  "LMSans9-Oblique" => EXCEPTION.family("Latin Modern Sans 9"),
  "LMSans12-Oblique" => EXCEPTION.family("Latin Modern Sans 12"),
  "LMSans17-Oblique" => EXCEPTION.family("Latin Modern Sans 17"),

  // Noto
  "NotoNaskhArabicUISemi-Bold" => EXCEPTION.family("Noto Naskh Arabic UI").weight(600),
  "NotoSansSoraSompengSemi-Bold" => EXCEPTION.family("Noto Sans Sora Sompeng").weight(600),
  "NotoSans-DisplayBlackItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedBlackItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedBold" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedExtraBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedExtraLightItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedLightItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedMediumItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedSemiBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayCondensedThinItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedBlackItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedBold" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedExtraBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedExtraLightItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedLightItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedMediumItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedSemiBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraCondensedThinItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayExtraLightItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayLightItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayMediumItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedBlackItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedBold" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedExtraBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedExtraLightItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedLightItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedMediumItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedSemiBoldItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplaySemiCondensedThinItalic" => EXCEPTION.family("Noto Sans Display"),
  "NotoSans-DisplayThinItalic" => EXCEPTION.family("Noto Sans Display"),

  // The following three postscript names are only used in the version 2.007
  // of the Noto Sans font. Other versions, while have different postscript
  // name, happen to have correct metadata.
  "NotoSerif-DisplayCondensedBold" => EXCEPTION.family("Noto Serif Display"),
  "NotoSerif-DisplayExtraCondensedBold" => EXCEPTION.family("Noto Serif Display"),
  "NotoSerif-DisplaySemiCondensedBold" => EXCEPTION.family("Noto Serif Display"),

  // New Computer Modern
  "NewCM08-Book" => EXCEPTION.family("New Computer Modern 08").weight(450),
  "NewCM08-BookItalic" => EXCEPTION.family("New Computer Modern 08").weight(450),
  "NewCM08-Italic" => EXCEPTION.family("New Computer Modern 08"),
  "NewCM08-Regular" => EXCEPTION.family("New Computer Modern 08"),
  "NewCM10-Bold" => EXCEPTION.family("New Computer Modern"),
  "NewCM10-BoldItalic" => EXCEPTION.family("New Computer Modern"),
  "NewCM10-Book" => EXCEPTION.family("New Computer Modern").weight(450),
  "NewCM10-BookItalic" => EXCEPTION.family("New Computer Modern").weight(450),
  "NewCM10-Italic" => EXCEPTION.family("New Computer Modern"),
  "NewCM10-Regular" => EXCEPTION.family("New Computer Modern"),
  "NewCMMath-Bold" => EXCEPTION.family("New Computer Modern Math"),
  "NewCMMath-Book" => EXCEPTION.family("New Computer Modern Math").weight(450),
  "NewCMMath-Regular" => EXCEPTION.family("New Computer Modern Math"),
  "NewCMMono10-Bold" => EXCEPTION.family("New Computer Modern Mono"),
  "NewCMMono10-BoldOblique" => EXCEPTION.family("New Computer Modern Mono"),
  "NewCMMono10-Book" => EXCEPTION.family("New Computer Modern Mono").weight(450),
  "NewCMMono10-BookItalic" => EXCEPTION.family("New Computer Modern Mono").weight(450),
  "NewCMMono10-Italic" => EXCEPTION.family("New Computer Modern Mono"),
  "NewCMMono10-Regular" => EXCEPTION.family("New Computer Modern Mono"),
  "NewCMSans08-Book" => EXCEPTION.family("New Computer Modern Sans 08").weight(450),
  "NewCMSans08-BookOblique" => EXCEPTION.family("New Computer Modern Sans 08").weight(450),
  "NewCMSans08-Oblique" => EXCEPTION.family("New Computer Modern Sans 08"),
  "NewCMSans08-Regular" => EXCEPTION.family("New Computer Modern Sans 08"),
  "NewCMSans10-Bold" => EXCEPTION.family("New Computer Modern Sans"),
  "NewCMSans10-BoldOblique" => EXCEPTION.family("New Computer Modern Sans"),
  "NewCMSans10-Book" => EXCEPTION.family("New Computer Modern Sans").weight(450),
  "NewCMSans10-BookOblique" => EXCEPTION.family("New Computer Modern Sans").weight(450).style(FontStyle::Oblique),
  "NewCMSans10-Oblique" => EXCEPTION.family("New Computer Modern Sans").style(FontStyle::Oblique),
  "NewCMSans10-Regular" => EXCEPTION.family("New Computer Modern Sans"),
  "NewCMSansMath-Regular" => EXCEPTION.family("New Computer Modern Sans Math"),
  "NewCMUncial08-Bold" => EXCEPTION.family("New Computer Modern Uncial 08"),
  "NewCMUncial08-Book" => EXCEPTION.family("New Computer Modern Uncial 08").weight(450),
  "NewCMUncial08-Regular" => EXCEPTION.family("New Computer Modern Uncial 08"),
  "NewCMUncial10-Bold" => EXCEPTION.family("New Computer Modern Uncial"),
  "NewCMUncial10-Book" => EXCEPTION.family("New Computer Modern Uncial").weight(450),
  "NewCMUncial10-Regular" => EXCEPTION.family("New Computer Modern Uncial"),

  // SimSun-ExtB is a CJK Extension B font, not an "ExtraBold" variant of
  // SimSun. Without this exception, `typographic_family()` strips the "ExtB"
  // suffix and merges it with SimSun, causing wrong font selection.
  "SimSun-ExtB" => EXCEPTION.family("SimSun-ExtB"),

  // STKaiti is a set of Kai fonts. Their weight values need to be corrected
  // according to their PostScript names.
  "STKaitiSC-Regular" => EXCEPTION.weight(400),
  "STKaitiTC-Regular" => EXCEPTION.weight(400),
  "STKaitiSC-Bold" => EXCEPTION.weight(700),
  "STKaitiTC-Bold" => EXCEPTION.weight(700),
  "STKaitiSC-Black" => EXCEPTION.weight(900),
  "STKaitiTC-Black" => EXCEPTION.weight(900),
};

pub(crate) fn find_exception(ps_name: &str) -> Option<Exception> {
  EXCEPTION_TABLE
    .iter()
    .find(|(name, _)| *name == ps_name)
    .map(|(_, exception)| *exception)
}

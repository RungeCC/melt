use serde::{Deserialize, Serialize};
use skrifa::FontRef;
use skrifa::raw::tables::layout::{ScriptList, ScriptRecord};
use skrifa::raw::types::Tag;
use skrifa::raw::{Offset, TableProvider, tables};
use std::collections::BTreeSet;

use crate::melt::repr::FontRepr;

fn meta_languages(
  font: &FontRef<'_>,
  tag: Tag,
) -> Option<BTreeSet<String>> {
  let meta = font.meta().ok()?;
  let data = meta.offset_data();
  let record = meta
    .data_maps()
    .iter()
    .find(|record| record.tag() == tag)?;
  let offset = record.data_offset().to_usize();
  let length = record.data_length() as usize;
  let bytes = data.read_array::<u8>(offset..offset + length).ok()?;
  std::str::from_utf8(bytes)
    .ok()
    .map(|languages| languages.split(", ").map(String::from).collect())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FontScript {
  tag: String,
  languages: BTreeSet<String>,
  default_language: Option<String>,
}

impl FontScript {
  fn from_script_record(
    script_list: &ScriptList,
    record: ScriptRecord,
  ) -> Self {
    let tag = record.script_tag().to_string();
    let (default_language, languages) =
      match record.script(script_list.offset_data()) {
        Ok(script) => {
          // The default language is the language system table that the
          // default offset points to; find its tag by matching the table
          // offsets.
          let default_offset = script.default_lang_sys_offset();
          let default_language = if default_offset.is_null() {
            None
          } else {
            let offset = default_offset.offset().to_u32() as usize;
            script
              .lang_sys_records()
              .iter()
              .find(|record| {
                record.lang_sys_offset().to_u32() as usize == offset
              })
              .map(|record| record.lang_sys_tag().to_string())
          };
          let languages = script
            .lang_sys_records()
            .iter()
            .map(|lang| lang.lang_sys_tag().to_string())
            .collect();
          (default_language, languages)
        }
        Err(_) => (None, BTreeSet::new()),
      };
    Self {
      tag,
      languages,
      default_language,
    }
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct FontScripts {
  scripts: BTreeSet<String>,
  languages: BTreeSet<String>,
  designed: BTreeSet<String>,
  supported: BTreeSet<String>,
}

impl FontScripts {
  fn scripts_from_script_list(
    script_list: Option<ScriptList>,
  ) -> Vec<FontScript> {
    script_list
      .map(|script_list| {
        script_list
          .script_records()
          .iter()
          .map(|record| FontScript::from_script_record(&script_list, *record))
          .collect()
      })
      .unwrap_or_default()
  }

  pub(crate) fn from_repr(repr: &FontRepr) -> Self {
    let font = &repr.font;
    let gpos = Self::scripts_from_script_list(
      font.gpos().ok().and_then(|table| table.script_list().ok()),
    );
    let gsub = Self::scripts_from_script_list(
      font.gsub().ok().and_then(|table| table.script_list().ok()),
    );
    let scripts = gpos
      .clone()
      .into_iter()
      .map(|script| script.tag)
      .chain(gsub.clone().into_iter().map(|script| script.tag))
      .collect();
    let languages = gpos
      .into_iter()
      .flat_map(|script| script.languages)
      .chain(gsub.into_iter().flat_map(|script| script.languages))
      .collect();
    FontScripts {
      scripts,
      languages,
      designed: meta_languages(font, tables::meta::DLNG).unwrap_or_default(),
      supported: meta_languages(font, tables::meta::SLNG).unwrap_or_default(),
    }
  }
}

use serde::{Deserialize, Serialize};
use skrifa::FontRef;
use skrifa::raw::tables::layout::{ScriptList, ScriptRecord};
use skrifa::raw::tables::meta::DataMapRecord;
use skrifa::raw::{Offset, TableProvider, tables};
use std::collections::BTreeSet;

use crate::melt::repr::FontRepr;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DesignedLanguages(BTreeSet<String>);

impl DesignedLanguages {
  pub fn from_skrifa_ref(font: &FontRef) -> Option<Self> {
    let meta = font.meta().ok()?;
    let data = meta.offset_data();
    let tag_data = |record: &DataMapRecord| {
      let offset = record.data_offset().to_usize();
      let length = record.data_length() as usize;
      data.read_array::<u8>(offset..offset + length).ok()
    };
    meta
      .data_maps()
      .iter()
      .find(|record| record.tag == tables::meta::DLNG)
      .and_then(|record| {
        tag_data(record).and_then(|bytes| {
          std::str::from_utf8(bytes).ok().map(|str| {
            DesignedLanguages(str.split(", ").map(String::from).collect())
          })
        })
      })
  }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct SupportedLanguages(BTreeSet<String>);

impl SupportedLanguages {
  pub fn from_skrifa_ref(font: &FontRef) -> Option<Self> {
    let meta = font.meta().ok()?;
    let data = meta.offset_data();
    let tag_data = |record: &DataMapRecord| {
      let offset = record.data_offset().to_usize();
      let length = record.data_length() as usize;
      data.read_array::<u8>(offset..offset + length).ok()
    };
    meta
      .data_maps()
      .iter()
      .find(|record| record.tag == tables::meta::SLNG)
      .and_then(|record| {
        tag_data(record).and_then(|bytes| {
          std::str::from_utf8(bytes).ok().map(|str| {
            SupportedLanguages(str.split(", ").map(String::from).collect())
          })
        })
      })
  }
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
    record: &ScriptRecord,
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
  designed: DesignedLanguages,
  supported: SupportedLanguages,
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
          .map(|record| FontScript::from_script_record(&script_list, record))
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
      designed: DesignedLanguages::from_skrifa_ref(&repr.font)
        .unwrap_or_default(),
      supported: SupportedLanguages::from_skrifa_ref(&repr.font)
        .unwrap_or_default(),
    }
  }
}

use crate::melt::repr::FontRepr;
use serde::{Deserialize, Serialize};
use skrifa::raw::TableProvider;
use skrifa::raw::tables::layout::FeatureList;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct FontFeatures(BTreeSet<String>);

impl FontFeatures {
  pub(crate) fn from_repr(repr: &FontRepr) -> Self {
    let font = &repr.font;
    let gpos = Self::features_from_feature_list(
      font.gpos().ok().and_then(|table| table.feature_list().ok()),
    );
    let gsub = Self::features_from_feature_list(
      font.gsub().ok().and_then(|table| table.feature_list().ok()),
    );

    FontFeatures(gpos.into_iter().chain(gsub).collect())
  }

  fn features_from_feature_list(
    features: Option<FeatureList<'_>>,
  ) -> BTreeSet<String> {
    features
      .map(|feature_list| {
        feature_list
          .feature_records()
          .iter()
          .map(|feature| feature.feature_tag().to_string())
          .collect()
      })
      .unwrap_or_default()
  }
}

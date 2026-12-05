mod melt;

mod wasm_host {
  use crate::melt;
  use serde_cbor::{from_reader, from_slice, to_vec};

  pub use wasm_minimal_protocol::*;

  initiate_protocol!();

  /// A CBOR byte string. serde's `Vec<u8>` impl expects a sequence, which
  /// `serde_cbor` cannot serve for byte strings, so the bytes must be taken
  /// from `visit_bytes` of `deserialize_any`.
  #[derive(Debug)]
  struct CborBytes(Vec<u8>);

  impl<'de> serde::Deserialize<'de> for CborBytes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: serde::Deserializer<'de>,
    {
      struct CborBytesVisitor;

      impl<'de> serde::de::Visitor<'de> for CborBytesVisitor {
        type Value = CborBytes;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
          f.write_str("a CBOR byte string")
        }

        fn visit_bytes<E: serde::de::Error>(
          self,
          v: &[u8],
        ) -> Result<Self::Value, E> {
          Ok(CborBytes(v.to_vec()))
        }

        fn visit_borrowed_bytes<E: serde::de::Error>(
          self,
          v: &'de [u8],
        ) -> Result<Self::Value, E> {
          Ok(CborBytes(v.to_vec()))
        }
      }

      deserializer.deserialize_any(CborBytesVisitor)
    }
  }

  /// Appends every face of the given font files to the persistent named
  /// container. Must only be called through typst's `plugin.transition`,
  /// which keeps the plugin's linear memory afterwards; the return value is
  /// discarded by typst. Panics on failure: a trapped instance is reliably
  /// discarded by the host and the transition call fails with it, while
  /// returned errors are not surfaced.
  #[wasm_func]
  pub fn load_fonts(fonts: &[u8]) -> Vec<u8> {
    let fonts = from_slice::<Vec<(String, CborBytes)>>(fonts)
      .unwrap_or_else(|err| panic!("failed to decode the fonts: {err}"));
    let fonts = fonts
      .into_iter()
      .map(|(name, CborBytes(data))| (name, data))
      .collect::<Vec<_>>();
    let count = melt::load_fonts(fonts);
    to_vec(&count).unwrap()
  }

  /// The names of every loaded font, sorted.
  #[wasm_func]
  pub fn font_names() -> Vec<u8> {
    to_vec(&melt::font_names()).unwrap()
  }

  /// The number of faces of every loaded font, by name.
  #[wasm_func]
  pub fn face_counts() -> Vec<u8> {
    to_vec(&melt::face_counts()).unwrap()
  }

  #[wasm_func]
  pub fn font_info_at(name: &[u8], index: &[u8]) -> Vec<u8> {
    let info = from_reader::<String, _>(name)
      .ok()
      .zip(from_reader::<u32, _>(index).ok())
      .and_then(|(name, index)| melt::font_info_at(&name, index as usize));
    to_vec(&info).unwrap()
  }

  #[wasm_func]
  pub fn glyphs_info_at(
    name: &[u8],
    index: &[u8],
    codepoints: &[u8],
  ) -> Vec<u8> {
    let glyphs = if let Ok(name) = from_reader::<String, _>(name)
      && let Ok(index) = from_reader::<u32, _>(index)
      && let Ok(codepoints) = from_reader::<Vec<u32>, _>(codepoints)
    {
      let codes = codepoints
        .into_iter()
        .map(std::char::from_u32)
        .collect::<Vec<Option<char>>>();
      melt::glyphs_info_at(&name, index as usize, codes.into_iter())
    } else {
      None
    };
    to_vec(&glyphs).unwrap()
  }

  #[wasm_func]
  pub fn glyphs_shapes_at(
    name: &[u8],
    index: &[u8],
    codepoints: &[u8],
  ) -> Vec<u8> {
    let shapes = if let Ok(name) = from_reader::<String, _>(name)
      && let Ok(index) = from_reader::<u32, _>(index)
      && let Ok(codepoints) = from_reader::<Vec<u32>, _>(codepoints)
    {
      let codes = codepoints
        .into_iter()
        .map(std::char::from_u32)
        .collect::<Vec<Option<char>>>();
      melt::glyphs_shapes_at(&name, index as usize, codes.into_iter())
    } else {
      None
    };
    to_vec(&shapes).unwrap()
  }
}

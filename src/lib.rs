// The library is only driven by the wasm host layer, which is gated to
// the wasm32 target: a native build exists for the tests alone, where
// every entry point is unreferenced and the liveness analysis would
// flag most of the library as dead.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod melt;

#[cfg(target_arch = "wasm32")]
mod wasm_host {
  use crate::melt;
  use serde_cbor::{from_reader, from_slice, to_vec};

  pub use wasm_minimal_protocol::*;

  initiate_protocol!();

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

  #[wasm_func]
  pub fn font_names() -> Vec<u8> {
    to_vec(&melt::font_names()).unwrap()
  }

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

  fn decode_glyph_args(
    name: &[u8],
    index: &[u8],
    codepoints: &[u8],
  ) -> Option<(String, u32, Vec<Option<char>>)> {
    let name = from_reader::<String, _>(name).ok()?;
    let index = from_reader::<u32, _>(index).ok()?;
    let codepoints = from_reader::<Vec<u32>, _>(codepoints).ok()?;
    let codes = codepoints
      .into_iter()
      .map(std::char::from_u32)
      .collect::<Vec<_>>();
    Some((name, index, codes))
  }

  #[wasm_func]
  pub fn glyphs_info_at(
    name: &[u8],
    index: &[u8],
    codepoints: &[u8],
  ) -> Vec<u8> {
    let glyphs = decode_glyph_args(name, index, codepoints).and_then(
      |(name, index, codes)| {
        melt::glyphs_info_at(&name, index as usize, codes.into_iter())
      },
    );
    to_vec(&glyphs).unwrap()
  }

  #[wasm_func]
  pub fn glyphs_shapes_at(
    name: &[u8],
    index: &[u8],
    codepoints: &[u8],
  ) -> Vec<u8> {
    let shapes = decode_glyph_args(name, index, codepoints).and_then(
      |(name, index, codes)| {
        melt::glyphs_shapes_at(&name, index as usize, codes.into_iter())
      },
    );
    to_vec(&shapes).unwrap()
  }
}

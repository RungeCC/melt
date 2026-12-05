//! The named container of parsed fonts persisted in the plugin's linear
//! memory.
//!
//! Typst's `plugin.transition` snapshots the plugin's linear memory after
//! the impure call and replays it for every subsequent pure call on the
//! derived module. Rust `static`s and leaked heap allocations live in
//! linear memory and thus survive the snapshot, while `thread_local!`
//! storage may be lowered to WebAssembly globals which do not - so TLS
//! must not be used here. This is what makes [`REGISTRY`] a singleton.
//!
//! The container is only ever appended to by [`Registry::load`], which
//! typst only reaches through `plugin.transition`; every other method
//! treats it as read-only, and no other operation (removal, rename, ...)
//! is supported. A wasm instance is single-threaded, so the mutex never
//! actually contends.

use crate::melt::repr::FontRepr;
use skrifa::raw::CollectionRef;
use std::collections::{BTreeMap, HashMap};
use std::sync::{LazyLock, Mutex, MutexGuard};

/// The singleton container, keyed by the names given on the typst side.
pub(crate) static REGISTRY: Registry = Registry {
  fonts: LazyLock::new(|| Mutex::new(HashMap::new())),
};

pub(crate) struct Registry {
  fonts: LazyLock<Mutex<HashMap<String, Vec<FontRepr<'static>>>>>,
}

impl Registry {
  fn fonts(&self) -> MutexGuard<'_, HashMap<String, Vec<FontRepr<'static>>>> {
    // The mutex cannot be poisoned: panics abort the instance (release
    // profile) and the host then discards it.
    self
      .fonts
      .lock()
      .unwrap_or_else(std::sync::PoisonError::into_inner)
  }

  pub(crate) fn load(&self, fonts: Vec<(String, Vec<u8>)>) -> usize {
    let mut parsed = Vec::new();
    for (position, (name, data)) in fonts.into_iter().enumerate() {
      // The bytes must outlive the call: leak them and let every face
      // borrow them for `'static`.
      let data: &'static [u8] = Box::leak(data.into_boxed_slice());
      let face_count =
        CollectionRef::new(data).map_or(1, |collection| collection.len());
      let mut faces = Vec::with_capacity(face_count as usize);
      for index in 0..face_count {
        faces.push(FontRepr::new(data, index).unwrap_or_else(|| {
          panic!(
            "failed to parse the face at collection index {index} \
             of the font {name:?} (position {position})"
          )
        }));
      }
      parsed.push((name, faces));
    }
    let mut fonts = self.fonts();
    for (name, faces) in parsed {
      // Unreachable through typst: `load-fonts` reports collisions before
      // reaching this point.
      assert!(
        !fonts.contains_key(&name),
        "a font named {name:?} already exists in the container",
      );
      fonts.insert(name, faces);
    }
    fonts.len()
  }

  /// The names of every loaded font, sorted for determinism.
  pub(crate) fn names(&self) -> Vec<String> {
    let mut names: Vec<String> = self.fonts().keys().cloned().collect();
    names.sort();
    names
  }

  /// The number of faces of every loaded font, by name. A `BTreeMap` so
  /// the serialized map is deterministic.
  pub(crate) fn face_counts(&self) -> BTreeMap<String, u32> {
    self
      .fonts()
      .iter()
      .map(|(name, faces)| {
        (name.clone(), u32::try_from(faces.len()).unwrap_or(u32::MAX))
      })
      .collect()
  }

  /// Runs `f` with the face at collection `index` of the named font, or
  /// `None` if the name is unknown or the index is out of range.
  pub(crate) fn with_font<T>(
    &self,
    name: &str,
    index: usize,
    f: impl FnOnce(&FontRepr<'static>) -> T,
  ) -> Option<T> {
    self.fonts().get(name)?.get(index).map(f)
  }
}

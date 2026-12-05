# CHANGELOGS

## 0.3.0

### Breaking Changes

- The stateless data-per-call API is removed: the package functions `fonts-collection-info`, `font-info`, `glyphs-info` and `glyphs-shapes` (and the corresponding `wasm_func`s `fonts_collection_info`, `glyphs_infos` and `glyphs_shapes`) are gone. Use the stateful container API instead: `load-fonts` followed by `font-names`, `font-info-at`, `contains`, `glyphs-info-at` and `glyphs-shapes-at`.
- The `ttf-parser` dependency is completely replaced by `skrifa`, and the `typst-library` dependency is removed entirely: the font information (family with style-suffix trimming, variant, flags, coverage) is now computed directly from the skrifa raw tables, mirroring the typst computation (including the font exception table keyed by PostScript name). Behavioral differences: the `phantom_points` field of glyph information is always `none` (skrifa does not expose phantom points), and glyph `name`s no longer include the synthesized names of fonts without a `post`/CFF name table entry.
- Glyph bounding boxes are now `f32` instead of `i16`: the `bbox` of glyph information and the `x_origin`/`y_origin`/`width`/`height` SVG metrics may be fractional for fonts with fractional outline coordinates (e.g. CFF), and are no longer truncated to integer font units.
- The package now requires typst >= 0.15 (`compiler = "0.15.0"`), the first version with the `plugin.transition` API used by the stateful container.

### Fixes

- `font-info`: the typst `coverage` is now the union of the codepoints of every unicode `cmap` subtable (with the ttf-parser per-format listing semantics), matching the typst engine exactly; the skrifa character map previously resolved only a single best subtable, missing codepoints that live in the other subtables (e.g. the Greek lunate sigma of the New Computer Modern fonts).
- `glyphs_shapes` / `glyphs-shapes`: the generated SVG `viewBox` now tightly wraps the glyph outline, fixing clipping of glyph ink extending beyond the glyph origin (negative left side bearing) and wrong widths for fonts with vertical metrics. The template now contains an extra `{x_origin}` placeholder, which is a visible change for `styles: function` users.
- `glyphs_infos` / `glyphs-info`: `horizontal_advance` was wrongly populated with the vertical advance.
- `glyphs-shapes`: codepoints that have no glyph in the font now yield `none` in the result array instead of causing an error.

### Additions

- New `wasm_func` `load_fonts` to append every face of a list of font files to a persistent container in the plugin's linear memory through typst's `plugin.transition` API (requires typst >= 0.13; panics on failure so the transition reliably fails). The container is a map keyed by the names given on the typst side, and new `wasm_func`s `font_names`, `face_counts`, `font_info_at`, `glyphs_info_at` and `glyphs_shapes_at` operate on it.
- New package functions `load-fonts(fonts, previous: none)`, `font-names(fonts)`, `font-info-at(fonts, name, index: 0)`, `glyphs-info-at(fonts, name, codepoints, index: 0)` and `glyphs-shapes-at(fonts, name, codepoints, index: 0, styles: auto)`: the stateful counterpart of the data-per-call API, where `fonts` is a dictionary of font name to font data. The container can be extended by passing a previous handle; name collisions are reported on the typst side, and fonts are never compared. Every face of a file is loaded (like `fonts-collection-info`), the file bytes are parsed once and shared by all of its faces, and the query functions address a face through its collection `index`.
- New package function `query-fonts(fonts, filter)` to query the loaded fonts by their computed metadata: `filter` is a pure `info -> bool` predicate over the font information dictionary (e.g. `info => info.typst.info.is_monospace` or a family name comparison), and the matches are returned as `(name, index, info)` dictionaries ordered by name and collection index.

## 0.2.0

### Lib Side Changes

- New `wasm_func`s `glyphs_infos` to retrieve glyph information for a list of Unicode codepoints.
- New `wasm_func`s `glyphs_shapes` to return a glyph shape information for a list of Unicode codepoints

#### Internal `FontInfo` Changes

- v0.1.0 `metrics` becomes `typst.metrics`, v0.1.0 `typst` becomes `typst.info`
- new entry `metrics` of `info`
- `typst.metrics` no more contains `italic_angle` field.
- `properties.names` contains all possible `name_id`s, and return all possible entries with corresponding `name_id`, each entry has a `language` and `platform_encoding` field.
- `properties.scripts` now contains `designed` and `supported` fields, as arrays of strings, from font's `meta` table.

### Package Side Changes

- New function `glyphs-info(data, index, codepoints)` to retrieve glyph information for a list of Unicode codepoints.
- New function `glyphs-shapes(data, index, codepoints, styles)` for getting array SVG string of glyphs in font of given Unicode codepoints, styles will be applied to SVG path.
- New function `svg-path-styles`, a utility function for generating dictionary of SVG path styles.
- Now `contains` function will check if the codepoint is a valid Unicode codepoint.

### Misc

- Publish script is renamed to `main.nu`
- Subcommand `build` is renamed to `release`, default release path is `release/`
- New subcommand `clean` for cleaning release artifacts
- Flag `--build (-b)` of subcommand `publish` is renamed to `--release (-r)`.

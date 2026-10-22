# CHANGELOGS

## Unreleased

### Fixes

- `glyphs_shapes` / `glyphs-shapes`: the generated SVG `viewBox` now tightly wraps the glyph outline, fixing clipping of glyph ink extending beyond the glyph origin (negative left side bearing) and wrong widths for fonts with vertical metrics. The template now contains an extra `{x_origin}` placeholder, which is a visible change for `styles: function` users.
- `glyphs_infos` / `glyphs-info`: `horizontal_advance` was wrongly populated with the vertical advance.
- `glyphs-shapes`: codepoints that have no glyph in the font now yield `none` in the result array instead of causing an error.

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

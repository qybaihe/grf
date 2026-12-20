# Bundled Fonts & Licensing

`grf` embeds two permissively licensed fonts so text measurement and rasterization
are 100% deterministic across native OSes and `wasm32-unknown-unknown` (host system
fonts are never consulted implicitly).

| File | Source | License | Size | Coverage |
| --- | --- | --- | --- | --- |
| `LiberationSans-Regular.ttf` | Liberation Fonts 2.1.5 (`liberationfonts/liberation-fonts`) | SIL Open Font License 1.1 (`LICENSE-LiberationSans.txt`) | ~73 KB | ASCII, Latin-1, Latin Extended-A/B, Greek, Cyrillic, arrows, math, currency; `kern` retained |
| `NotoSansSC-Common2500.ttf` | Noto Sans SC Regular (`google/fonts/ofl/notosanssc`) | SIL Open Font License 1.1 (`OFL-NotoSansSC.txt`) | ~812 KB | Top 2,500 Simplified Chinese characters by corpus frequency plus all glyphs used across `benches/corpus/`, `benches/dogfood/cases/`, `examples/` (incl. `examples/themes/`), and `tests/` (2,525 Han ideographs total, incl. `拣`, `書`, `込`), enclosed numerals `①–⑩` (`U+2460–2469`), CJK punctuation (`U+3000–303F`), Hiragana/Katakana (`U+3040–30FF`), Fullwidth Forms (`U+FF00–FFEF`), arrows, box-drawing, geometric & misc symbols (`U+2500–26FF`), checkmarks |

## Subsetting

Both fonts were subsetted with `pyftsubset` (`fontTools`), dropping hinting and
OpenType layout tables (`GSUB`, `GPOS`, `GDEF`, `BASE`, `JSTF`, vertical metrics)
while keeping `cmap`, `glyf`, `loca`, `hmtx`, `hhea`, `head`, `maxp`, `name`, and
(for Liberation Sans) `kern`. Phase 2A trimmed the CJK subset from the top 3,000
to the top 2,500 Simplified Chinese characters (keeping every glyph exercised by
the benchmark/dogfood/example/test corpora) to leave binary-size headroom under
the `< 2,000,000` byte budget; coverage is locked by
`embedded_fonts_cover_realworld_cjk_and_enclosed_numerals` in
`tests/realworld_regression.rs`.

```sh
pyftsubset NotoSansSC-Regular.ttf \
  --output-file=NotoSansSC-Common2500.ttf \
  --text-file=common_2500_plus_symbols.txt \
  --layout-features='' --no-hinting \
  --drop-tables+=GSUB,GPOS,GDEF,BASE,JSTF,vhea,vmtx,VORG \
  --name-IDs='0,1,2,3,4,5,6,13,14'
```

## Embedded Storage (`.ttf.zlib`)

To keep native and WASM release binaries comfortably under the `< 2,000,000` byte
budget (including Linux x86_64 ELF), `src/font.rs` embeds lossless zlib-compressed
copies (`LiberationSans-Regular.ttf.zlib`, `NotoSansSC-Common2500.ttf.zlib`) and
inflates them once per process via `fdeflate::Decompressor` (cached in a
`OnceLock`, zero extra dependencies). The canonical `.ttf` files remain unchanged
in this directory; `embedded_zlib_fonts_match_ttf_sources_byte_for_byte` in
`src/font.rs` verifies byte-for-byte equality. Regenerate after any subsetting change:

```sh
python3 -c 'import zlib, pathlib
for p in pathlib.Path("assets/fonts").glob("*.ttf"):
    p.with_suffix(".ttf.zlib").write_bytes(zlib.compress(p.read_bytes(), 9))'
```

## Full CJK / Rare Glyph Coverage

For rare ideographs, Traditional Chinese variants, or custom corporate fonts, pass
`--font <file.ttf|otf|ttc>` on the CLI or `FontSet::add_font_bytes(&bytes)` in the
library (including WASM). User fonts take precedence over embedded fonts.

Even without an external font, codepoints missing from the embedded subset use a
deterministic East Asian Width fallback (`1.0 em` for Wide/Fullwidth CJK, `0.0 em`
for combining marks, `0.6 em` otherwise), so layout coordinates never depend on the
host machine.

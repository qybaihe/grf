# Bundled Fonts & Licensing

`grf` embeds two permissively licensed fonts so text measurement and rasterization
are 100% deterministic across native OSes and `wasm32-unknown-unknown` (host system
fonts are never consulted implicitly).

| File | Source | License | Size | Coverage |
| --- | --- | --- | --- | --- |
| `LiberationSans-Regular.ttf` | Liberation Fonts 2.1.5 (`liberationfonts/liberation-fonts`) | SIL Open Font License 1.1 (`LICENSE-LiberationSans.txt`) | ~73 KB | ASCII, Latin-1, Latin Extended-A/B, Greek, Cyrillic, arrows, math, currency; `kern` retained |
| `NotoSansSC-Common3000.ttf` | Noto Sans SC Regular (`google/fonts/ofl/notosanssc`) | SIL Open Font License 1.1 (`OFL-NotoSansSC.txt`) | ~971 KB | Top 3,000 Simplified Chinese characters by corpus frequency plus benchmark-uncovered glyphs (`拣`, `書`, `込`), enclosed numerals `①–⑩` (`U+2460–2469`), CJK punctuation (`U+3000–303F`), Hiragana/Katakana (`U+3040–30FF`), Fullwidth Forms (`U+FF00–FFEF`), arrows, box-drawing, geometric & misc symbols (`U+2500–26FF`), checkmarks |

## Subsetting

Both fonts were subsetted with `pyftsubset` (`fontTools`), dropping hinting and
OpenType layout tables (`GSUB`, `GPOS`, `GDEF`, `BASE`, `JSTF`, vertical metrics)
while keeping `cmap`, `glyf`, `loca`, `hmtx`, `hhea`, `head`, `maxp`, `name`, and
(for Liberation Sans) `kern`.

```sh
pyftsubset NotoSansSC-Regular.ttf \
  --output-file=NotoSansSC-Common3000.ttf \
  --text-file=common_3000_plus_symbols.txt \
  --layout-features='' --no-hinting \
  --drop-tables+=GSUB,GPOS,GDEF,BASE,JSTF,vhea,vmtx,VORG \
  --name-IDs='0,1,2,3,4,5,6,13,14'
```

## Full CJK / Rare Glyph Coverage

For rare ideographs, Traditional Chinese variants, or custom corporate fonts, pass
`--font <file.ttf|otf|ttc>` on the CLI or `FontSet::add_font_bytes(&bytes)` in the
library (including WASM). User fonts take precedence over embedded fonts.

Even without an external font, codepoints missing from the embedded subset use a
deterministic East Asian Width fallback (`1.0 em` for Wide/Fullwidth CJK, `0.0 em`
for combining marks, `0.6 em` otherwise), so layout coordinates never depend on the
host machine.

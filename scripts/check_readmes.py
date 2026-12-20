#!/usr/bin/env python3
"""Verify grf's root README, 22 localized READMEs, and local SVG assets.

Checks:
  1. All 23 README files exist (English + 22 localized languages).
  2. Language switcher bars (top & bottom) contain all 23 languages with valid
     relative links and the current language bolded.
  3. Every local Markdown link, HTML <img src>, and #anchor resolves.
  4. All 22 localized READMEs have identical fenced code blocks to root README.md.
  5. Key benchmark figures (1.70, 1,698,816, 1.98, 1,979,976, 192, 223, 188, 60, 54, 15/15, 22, 6.64, 379.40) appear.
  6. Non-Latin-script READMEs have genuine target-script prose with no leftover
     untranslated English paragraphs or placeholder markers.
  7. Arabic & Persian READMEs use proper <div dir="rtl"> / <div dir="ltr"> blocks.
  8. docs/assets/*.svg are self-contained (no external shields.io / remote assets).

Usage:
    python3 scripts/check_readmes.py
"""

from __future__ import annotations

import pathlib
import re
import sys
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parent.parent

LANGS = [
    ("en", "English", None),
    ("zh", "简体中文", "CJK"),
    ("zh-TW", "繁體中文", "CJK"),
    ("ja", "日本語", "JA"),
    ("ko", "한국어", "HANGUL"),
    ("tr", "Türkçe", "LATIN"),
    ("ru", "Русский", "CYRILLIC"),
    ("vi", "Tiếng Việt", "LATIN"),
    ("th", "ไทย", "THAI"),
    ("de", "Deutsch", "LATIN"),
    ("es", "Español", "LATIN"),
    ("fr", "Français", "LATIN"),
    ("uk", "Українська", "CYRILLIC"),
    ("pl", "Polski", "LATIN"),
    ("pt-BR", "Português (Brasil)", "LATIN"),
    ("ar", "العربية", "ARABIC"),
    ("fa", "فارسی", "ARABIC"),
    ("id", "Bahasa Indonesia", "LATIN"),
    ("it", "Italiano", "LATIN"),
    ("el", "Ελληνικά", "GREEK"),
    ("ml", "മലയാളം", "MALAYALAM"),
    ("ur-Latn", "Roman Urdu", "LATIN"),
    ("ro", "Română", "LATIN"),
]

KEY_NUMBERS = ["1.70", "1,698,816", "1.98", "1,979,976", "192", "223", "188", "60", "54", "22", "6.64", "379.40"]
STALE_SIZE_PATTERNS = ["< 1.9 MB", "1.89 MB", "1.90 MB", "1.90 MiB", "1,995,984", "1,894,032", "1,979,424", "190×", "190x", "190배", "体积小 190", "體積小 190"]
PLACEHOLDERS = ["TODO", "TBD", "FIXME", "Lorem ipsum", "[translate", "<placeholder>", "\ufffd"]

SCRIPT_RANGES = {
    "CJK": [(0x4E00, 0x9FFF)],
    "JA": [(0x3040, 0x30FF), (0x4E00, 0x9FFF)],
    "HANGUL": [(0xAC00, 0xD7AF), (0x1100, 0x11FF)],
    "CYRILLIC": [(0x0400, 0x04FF)],
    "ARABIC": [(0x0600, 0x06FF)],
    "THAI": [(0x0E00, 0x0E7F)],
    "GREEK": [(0x0370, 0x03FF), (0x1F00, 0x1FFF)],
    "MALAYALAM": [(0x0D00, 0x0D7F)],
}


def readme_path(code: str) -> pathlib.Path:
    return ROOT / "README.md" if code == "en" else ROOT / "docs" / "readme" / f"README_{code}.md"


def expected_switcher_target(current: str, target: str) -> str:
    if current == "en":
        return "README.md" if target == "en" else f"docs/readme/README_{target}.md"
    return "../../README.md" if target == "en" else f"README_{target}.md"


def strip_fenced_blocks(text: str) -> str:
    return re.sub(r"```[a-zA-Z]*\n.*?```", "", text, flags=re.S)


def extract_fenced_blocks(text: str) -> list[tuple[str, str]]:
    return [(m.group(1), m.group(2).rstrip("\n")) for m in re.finditer(r"```([a-zA-Z]*)\n(.*?)```", text, flags=re.S)]


def github_slug(heading: str) -> str:
    clean = re.sub(r"[`*_~]", "", heading).strip().lower()
    clean = re.sub(r"[^\w\- \u0080-\uffff]", "", clean)
    return clean.replace(" ", "-")


def collect_anchors(text: str) -> set[str]:
    anchors = set(re.findall(r'<a\s+(?:name|id)="([^"]+)"', text))
    anchors.update(re.findall(r'<[^>]+\s(?:name|id)="([^"]+)"', text))
    for line in strip_fenced_blocks(text).splitlines():
        m = re.match(r"^#{1,6}\s+(.+?)\s*#*$", line)
        if m:
            anchors.add(github_slug(m.group(1)))
    return anchors


def count_script_chars(text: str, script: str) -> int:
    ranges = SCRIPT_RANGES[script]
    return sum(1 for ch in text if any(lo <= ord(ch) <= hi for lo, hi in ranges))


def prose_segments(text: str) -> list[str]:
    """Extract prose lines (headings, paragraphs, bullets, table text cells) without code/URLs."""
    no_code = strip_fenced_blocks(text)
    segs: list[str] = []
    for line in no_code.splitlines():
        s = line.strip()
        if not s or s.startswith("<") or s.startswith("| ---") or s.startswith("| :-:"):
            continue
        if "README_" in s and " · " in s:
            continue
        # Drop badge images [![alt](img)](href), inline code, link targets, and html tags.
        s = re.sub(r"\[!\[[^\]]*\]\([^)]*\)\]\([^)]*\)", "", s)
        s = re.sub(r"!\[[^\]]*\]\([^)]*\)", "", s)
        s = re.sub(r"`[^`]*`", "", s)
        s = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", s)
        s = re.sub(r"<[^>]+>", " ", s)
        s = re.sub(r"https?://\S+", "", s)
        if s.startswith("|"):
            cells = [c.strip() for c in s.strip("|").split("|")]
            segs.extend(c for c in cells if c)
        else:
            segs.append(s)
    return [seg for seg in segs if seg.strip(" -*#0123456789.")]


def main() -> int:
    errors: list[str] = []
    total_links_checked = 0

    # 1. Existence
    readmes: dict[str, str] = {}
    for code, name, _ in LANGS:
        p = readme_path(code)
        if not p.exists():
            errors.append(f"MISSING README: {p.relative_to(ROOT)}")
        else:
            readmes[code] = p.read_text(encoding="utf-8")
    if errors:
        for e in errors:
            print("ERROR:", e)
        return 1

    en_blocks = extract_fenced_blocks(readmes["en"])
    en_prose = set(prose_segments(readmes["en"]))

    for code, name, script in LANGS:
        p = readme_path(code)
        text = readmes[code]
        rel = p.relative_to(ROOT)

        # Placeholders / replacement chars
        no_code_all = strip_fenced_blocks(text)
        for ph in PLACEHOLDERS:
            if ph in text:
                errors.append(f"{rel}: contains placeholder/invalid marker {ph!r}")

        # 2. Switcher bars (must appear at top and bottom)
        switcher_lines = [ln for ln in text.splitlines() if ln.count("README_") >= 20 and " · " in ln]
        if len(switcher_lines) != 2:
            errors.append(f"{rel}: expected 2 language switcher bars (top & bottom), found {len(switcher_lines)}")
        for idx, bar in enumerate(switcher_lines):
            if f"**{name}**" not in bar:
                errors.append(f"{rel} switcher #{idx + 1}: current language **{name}** not bolded")
            for t_code, t_name, _ in LANGS:
                if t_code == code:
                    continue
                expected_href = expected_switcher_target(code, t_code)
                if f"[{t_name}]({expected_href})" not in bar:
                    errors.append(f"{rel} switcher #{idx + 1}: missing/wrong link [{t_name}]({expected_href})")

        # 3. Local links, images, anchors
        anchors = collect_anchors(text)
        targets: list[str] = []
        targets.extend(re.findall(r'\]\(([^)\s]+)(?:\s+"[^"]*")?\)', text))
        targets.extend(re.findall(r'<img\s+[^>]*src="([^"]+)"', text))
        for raw in targets:
            if raw.startswith(("http://", "https://", "mailto:")):
                continue
            total_links_checked += 1
            if raw.startswith("#"):
                frag = raw[1:]
                if frag and frag not in anchors:
                    errors.append(f"{rel}: broken in-page anchor #{frag}")
                continue
            path_part, _, frag = raw.partition("#")
            resolved = (p.parent / path_part).resolve()
            try:
                resolved.relative_to(ROOT.resolve())
            except ValueError:
                errors.append(f"{rel}: link escapes repository: {raw}")
                continue
            if not resolved.exists():
                errors.append(f"{rel}: broken local link {raw} -> {resolved}")

        # 4. Matching fenced code blocks
        if code != "en":
            blocks = extract_fenced_blocks(text)
            if blocks != en_blocks:
                errors.append(f"{rel}: fenced code blocks differ from English README.md "
                              f"({len(blocks)} blocks vs {len(en_blocks)})")

        # 5. Key benchmark numbers
        for num in KEY_NUMBERS:
            if num not in text:
                errors.append(f"{rel}: missing key benchmark number {num!r}")
        for stale in STALE_SIZE_PATTERNS:
            if stale in text:
                errors.append(f"{rel}: stale pre-MCP binary size/ratio {stale!r}")
        if "< 2 MB" not in text:
            errors.append(f"{rel}: missing '< 2 MB' tagline")
        if not re.search(r"15\s*/\s*15", text):
            errors.append(f"{rel}: missing '15 / 15' autofix result")

        # 6. Non-Latin script translation coverage
        if script and script != "LATIN":
            segs = prose_segments(text)
            target_chars = sum(count_script_chars(seg, script) for seg in segs)
            if target_chars < 600:
                errors.append(f"{rel}: suspiciously few {script} characters in prose ({target_chars})")
            for seg in segs:
                # Any full English prose paragraph left untranslated?
                if len(seg) > 35 and seg in en_prose:
                    errors.append(f"{rel}: untranslated English segment: {seg[:80]!r}")
                letters = sum(1 for ch in seg if unicodedata.category(ch).startswith("L"))
                native = count_script_chars(seg, script)
                if letters >= 25 and native == 0 and not seg.startswith(("- [", "grf ", "cargo ", "python3 ")):
                    # Allow canonical theme lists like `github-light` if backticks were stripped, only flag sentences
                    words = seg.split()
                    if len(words) >= 6 and all(ord(c) < 0x500 for c in seg):
                        errors.append(f"{rel}: likely untranslated English prose: {seg[:80]!r}")

        # 7. RTL structure for ar / fa
        if code in ("ar", "fa"):
            if '<div dir="rtl">' not in text:
                errors.append(f"{rel}: missing <div dir=\"rtl\">")
            ltr_blocks = text.count('<div dir="ltr">')
            if ltr_blocks < 8:
                errors.append(f"{rel}: expected LTR wrappers around code/prompt blocks, found {ltr_blocks}")

        # 8. No shields.io external badges in Markdown
        if "shields.io" in text:
            errors.append(f"{rel}: uses external shields.io badge instead of local docs/assets/*.svg")

    # 9. Self-contained SVG assets
    assets = sorted((ROOT / "docs" / "assets").glob("*.svg"))
    if len(assets) < 10:
        errors.append(f"docs/assets: expected >= 10 SVG assets, found {len(assets)}")
    for svg in assets:
        content = svg.read_text(encoding="utf-8")
        scrubbed = content.replace('xmlns="http://www.w3.org/2000/svg"', "")
        if re.search(r'(?:href|src)\s*=\s*"https?://', scrubbed) or "shields.io" in scrubbed:
            errors.append(f"{svg.relative_to(ROOT)}: external network reference found")
        if "@import" in scrubbed:
            errors.append(f"{svg.relative_to(ROOT)}: external CSS @import found")

    print(f"Checked {len(readmes)} READMEs ({len(readmes) - 1} localized + English)")
    print(f"Verified {total_links_checked} local file/image/anchor links")
    print(f"Verified {len(en_blocks)} identical code blocks per localized README")
    print(f"Verified {len(assets)} self-contained local SVG assets")

    if errors:
        print(f"\nFAILED with {len(errors)} error(s):")
        for e in errors:
            print("  -", e)
        return 1
    print("OK: 0 broken links, 0 missing translations, all checks passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())

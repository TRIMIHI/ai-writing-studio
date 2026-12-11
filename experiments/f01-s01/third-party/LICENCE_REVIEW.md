# Licence review: experiments/f01-s01 (Windows x64 build set)

Generated 2026-12-11. Scope: the 148 crates that `cargo tree --target x86_64-pc-windows-msvc -e normal,build` shows for the pinned Cargo.lock (byte-identical to the reviewed R02A lock apart from the root package name). The project licence is GPL-3.0-or-later.

Full texts: `THIRD_PARTY_LICENSES.txt`. Component list: `sbom.cdx.json` (CycloneDX 1.5, SHA-256 from Cargo.lock).

## Licence expressions

| Count | Expression (Cargo.toml) |
|---|---|
| 87 | MIT OR Apache-2.0 |
| 20 | Apache-2.0 OR MIT |
| 8 | MIT |
| 4 | Apache-2.0 |
| 4 | Unicode-3.0 |
| 3 | MIT/Apache-2.0 |
| 2 | Zlib OR Apache-2.0 OR MIT |
| 2 | BSL-1.0 |
| 2 | MIT OR Apache-2.0 OR Zlib |
| 2 | MIT OR Zlib OR Apache-2.0 |
| 2 | BSD-3-Clause OR Apache-2.0 |
| 2 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| 2 | BSD-2-Clause OR Apache-2.0 OR MIT |
| 1 | 0BSD OR MIT OR Apache-2.0 |
| 1 | Unlicense OR MIT |
| 1 | Apache-2.0 AND MIT |
| 1 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 |
| 1 | Zlib |
| 1 | ISC |
| 1 | Apache-2.0/MIT |
| 1 | Apache-2.0 OR GPL-2.0-only |

## Compatibility with GPL-3.0-or-later

- MIT, Apache-2.0, BSD-2/3-Clause, ISC, 0BSD, Zlib, BSL-1.0, Unlicense, Unicode-3.0: permissive, compatible with GPLv3 when their notices are kept.
- `self_cell` 1.3.0 is `Apache-2.0 OR GPL-2.0-only`: Apache-2.0 is elected, because GPL-2.0-only cannot be combined with GPL-3.0.
- Dual MIT/Apache crates: either licence may be used; both texts are kept where the crate ships them.
- `epaint_default_fonts` 0.38.0 (font review 2026-12-11, not legal advice). With candidate A's features (`default_fonts` on, `monochrome_emoji_fonts` off, checked with `cargo tree -e features`) the binary embeds three fonts:
  - `Ubuntu-Light.ttf` under the Ubuntu Font Licence 1.0. It allows the font to be bundled and embedded in software and redistributed, on conditions: keep the copyright notice and licence text with each copy, keep the font name unmodified, and do not relicense the font itself. The program around it can stay GPL-3.0-or-later; the font stays under its own licence. The FSF licence list could not be read from here, so there is no FSF statement on this licence in this review.
  - `Hack-Regular.ttf` under the MIT licence (Source Foundry), with the Bitstream Vera licence for the original Vera glyphs (keep the notice, do not sell the font on its own, renamed if modified). Text added to THIRD_PARTY_LICENSES.txt on 2026-12-11; it was missing before.
  - `egui-icons.ttf`, a five-glyph subset of emoji-icon-font under the MIT licence (text already included; subset notice added).
  - `NotoEmoji-Regular.ttf` and the full `emoji-icon-font.ttf` (OFL-1.1) are not compiled into this build.
  - Conclusion: shipping is possible if all three texts travel with every release, which THIRD_PARTY_LICENSES.txt now does. The simplest way to avoid the question entirely is to turn off `default_fonts` and use only Windows system fonts through `system_fonts`; that needs one more window probe to confirm Vietnamese text still renders. A person should still read this before the first public release.
  - System-fonts probe F04, run 48861773782 on a free windows-2025 runner (2026-12-11, success). Built twice from a05f517: with egui's fonts and with `--no-default-features` (no `default_fonts`, so none of the three fonts above are in the binary). All 146 precomposed Vietnamese letters and 8 combining marks were found in every case. Without egui's fonts the system fallback used Arial and Consolas; loading `segoeui.ttf` and `consola.ttf` from `%WINDIR%\Fonts` alone, with the fallback off, also covered everything. With egui's fonts on, Ubuntu-Light and Hack did not cover every Vietnamese letter on their own: the system fallback supplied Arial and Consolas for some. The exe without fonts is 11.57 MB against 12.25 MB. The check asked the font engine whether each character has a glyph; a person has not looked at the rendered text yet. Segoe UI and Consolas are read from the user's own Windows install at run time, not shipped, so they add no redistribution licence. Recommendation: drop `default_fonts`, load Segoe UI and Consolas at start, keep the system fallback on for any missing character, and remove the three font texts from the release bundle when that change lands.

## Crates that ship no licence file

These 14 published crates have a licence in Cargo.toml but no licence file in the archive. For the Apache-2.0 option the standard text is reproduced (copied from another crate in this set); for BSL-1.0 the standard text is reproduced. The upstream repositories were not read.

- accesskit 0.25.2 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- accesskit_consumer 0.39.3 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- accesskit_windows 0.35.3 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- accesskit_winit 0.34.3 (Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- clipboard-win 5.5.0 (BSL-1.0): no file in crate; standard BSL-1.0 text
- ecolor 0.38.0 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- eframe 0.38.0 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- egui 0.38.0 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- egui-wgpu 0.38.0 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- egui-winit 0.38.0 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- egui_system_font_provider 0.38.0 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- emath 0.38.0 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- epaint 0.38.0 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text
- profiling 1.0.18 (MIT OR Apache-2.0): no file in crate; Apache-2.0 elected, standard text

## Vulnerability check

OSV (api.osv.dev) was queried on 2026-12-10 07:58 UTC for exactly these 148 versions plus redb 5.0.1: 0 advisories at read time. A fresh query on 2026-12-11 could not be made from this environment (the host is not allowed here), so the result is one day old. No RustSec database copy was checked.

## Not covered

- Crates for other targets (Linux, macOS, Android) that are in Cargo.lock but not built on Windows.
- Build-script and native-code review (see the R02 native boundary documents).
- Legal advice: this is an engineering inventory, not a legal opinion.

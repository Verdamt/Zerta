# Third-Party Notices and Attribution — ZERTA

**ZERTA** is a clean-room, Rust-native desktop application inspired by and faithfully recreating the visual design and user experience of **eDEX-UI**.

ZERTA is licensed under the **GNU General Public License v3.0 (GPL-3.0)**. See [`LICENSE`](LICENSE) for the full verbatim license text.

---

## Upstream Inspiration & Derivative Work Notice

### eDEX-UI
- **Original Project**: [eDEX-UI](https://github.com/GitSquared/edex-ui) (v2.2.8, commit `04a00c4`)
- **Copyright**: Copyright © 2017–2021 Gabriel "Squared" Saillard (`gabriel@saillard.dev`)
- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Modifications**: Rewritten natively in Rust without Electron, Node.js, or Chromium; rebranded strictly as **ZERTA**; security-hardened (removal of unauthenticated localhost WebSockets, elimination of HTML/JS/CSS injection, POSIX shell escaping, offline-first privacy defaults); proprietary fonts removed.

---

## Third-Party Assets & Referenced Data

### Typography (SIL Open Font License 1.1)
1. **Saira** (Default ZERTA UI Typeface — Static `Saira-Medium.ttf` (`wght=500`) & `Saira-Light.ttf` (`wght=300`), bundled in `assets/fonts/` alongside `SAIRA_OFL.txt`)
   - **Authors**: Héctor Gatti & Omnibus-Type Team (`google/fonts`, no Reserved Font Name declared)
   - **License**: SIL Open Font License, Version 1.1 (OFL-1.1)
2. **Fira Mono** (Terminal Monospace — `assets/fonts/FiraMono-Regular.ttf`, decompressed from SIL OFL-1.1 `FuraMono NF` v3.111)
   - **Copyright**: Copyright © 2012–2014 The Mozilla Foundation and Telefonica S.A.; Carrois Corporate GbR & Edenspiekermann AG
   - **License**: SIL Open Font License, Version 1.1 (OFL-1.1)
3. **Fira Code** (Terminal Monospace with Ligatures — `assets/fonts/FiraCode-Regular.ttf`)
   - **Copyright**: Copyright © 2012–2015 The Fira Code Project Authors (Nikita Prokopov, Carrois Corporate, Edenspiekermann AG)
   - **License**: SIL Open Font License, Version 1.1 (OFL-1.1)

> **Explicit Exclusion Notice**: The proprietary commercial fonts `United Sans Light` and `United Sans Medium` (Copyright 2006 House Industries / Brand Design Co., Inc., Tal Leming) present in the upstream reference repository are **NOT** redistributed with ZERTA. Users who hold a valid font license may install custom fonts locally under `~/.config/zerta/fonts/`.

### Globe Geometry & Concept
- **ENCOM Globe** (`grid.json` geodesic hexasphere geometry & visualization inspiration)
  - **Author**: Rob "arscan" Scanlon (`https://github.com/arscan/encom-globe`)
  - **License**: MIT License

### Audio Sound Effects (Bundled in `assets/audio/`, Activated via `--features audio`)
- **UI Sound Effects** (13 WAV cues: `alarm`, `denied`, `error`, `expand`, `folder`, `granted`, `info`, `keyboard`, `panels`, `scan`, `stdin`, `stdout`, `theme`)
  - **Composer**: IceWolf (contributed to eDEX-UI v2.1+ under GPL-3.0)
  - **License**: GNU General Public License v3.0 (GPL-3.0)

### Virtual Keyboard Layouts & Boot Log (Bundled in `assets/kb_layouts/` & `assets/misc/`)
- **19 Multi-Language Keyboard Layouts** (`da-DK`, `de-DE`, `en-COLEMAK`, `en-DVORAK`, `en-GB`, `en-NORMAN`, `en-US`, `en-WORKMAN` [repaired], `es-ES`, `es-LAT`, `fr-BEPO`, `fr-FR`, `hu-HU`, `it-IT`, `nl-BE`, `pt-BR`, `sv-SE`, `tr-TR-F`, `tr-TR-Q`) & **Rebranded ZERTA Boot Log** (`assets/misc/boot_log.txt`)
  - **Origin**: Derived from eDEX-UI v2.2.8 (Copyright © 2017–2021 Gabriel "Squared" Saillard), rebranded strictly for ZERTA
  - **License**: GNU General Public License v3.0 (GPL-3.0)

### File Icons (Bundled in `assets/icons/file-icons.json` & `file-icons-rules.json`)
- **1,664 SVG File Icons & 1,834 Compiled Matcher Rules**
  - **Sources & Licenses**:
    - `file-icons/atom` & `file-icons/source` — MIT License
    - `DevOpicons`, `MFixx`, `bytesize-icons` — MIT License
    - **Font Awesome Free 5.15.4** (`@fontawesome`, `https://fontawesome.com/license/free`) — Icons: **CC-BY-4.0** (Creative Commons Attribution 4.0 International); Fonts: SIL OFL-1.1; Code: MIT License
    - Custom UI/config SVG paths — GNU General Public License v3.0 (GPL-3.0)

---

## Rust Crate Dependencies

All Rust crate dependencies in `Cargo.lock` are validated via `cargo-deny` (`deny.toml`) and use permissive licenses (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `MPL-2.0`, `Zlib`, `Unicode-3.0`, `CC0-1.0`) compatible with GPL-3.0 distribution.

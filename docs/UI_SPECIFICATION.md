# ZERTA — Visual & UI Specification (Pixel-Level Blueprint)

> [!NOTE]
> **Historical Phase 2 Reference Baseline:** This pixel-level specification documents the original Phase 2 reverse-engineering of eDEX-UI v2.2.8's CSS/layout/theme geometry (including its 21 themes, 6 layout presets, and virtual keyboard). Starting in `v0.1.3` through **`v0.1.11`**, ZERTA transitioned to the **VERDAMT Obsidian** HUD (`Command` + `Zen` layouts, collapsible Inspector Rail `SYS | GLOBE | FILES | RADAR`, 5 curated themes, sub-second emblem calibration intro, windowed-first native titlebar, and zero virtual keyboard). See [`docs/RUST_ARCHITECTURE.md`](RUST_ARCHITECTURE.md), [`docs/USER_GUIDE.md`](USER_GUIDE.md), and [`CHANGELOG.md`](../CHANGELOG.md) for current `v0.1.11` UI behavior.

**Document Status:** Historical Baseline (Phase 2 — Upstream Visual Blueprint)  
**Sources Verified:** All 20 stylesheets in `edex-ui-reference/src/assets/css/`, all 21 themes in `src/assets/themes/`, `src/assets/vendor/encom-globe.js` shaders, and official screenshots (`screenshot_default.png`, `screenshot_blade.png`, `screenshot_disrupted.png`, `screenshot_horizon.png`).

---

## 1. Coordinate System & Responsive Viewport Units

eDEX-UI defines **almost every dimension, border, padding, and font size in CSS viewport units (`vh` and `vw`)**, designed around a **1920×1080 (16:9)** baseline where:
- `1.0 vh = 10.8 px` (at 1080p)
- `1.0 vw = 19.2 px` (at 1080p)
- Hairline border `0.092vh ≈ 1.0 px` at 1080p
- Standard accent border `0.18vh` / `0.19vh ≈ 2.0 px` at 1080p

In ZERTA (`crates/ui`), all layout metrics MUST be computed via a pure layout helper:
```rust
pub struct ViewportUnits {
    pub vw: f32, // viewport_width / 100.0
    pub vh: f32, // viewport_height / 100.0
    pub aspect: AspectClass,
}
```
with hairline stroke clamping `max(0.092 * vh, 1.0)` logical pixels so borders remain crisp on lower-DPI screens (e.g., 1366×768 or 960×540 windowed mode).

---

## 2. Main Screen Layout Architecture (16:9 Standard Preset)

```
┌──────────────────────────────────────────────────────────────────────────────────────────┐ 0.0vh
│[PANEL         SYSTEM]│[TERMINAL                                  MAIN SHELL]│[PANEL  NET]│ 0.74vh..1.85vh
├──────────────────────┼──────────────────────────────────────────────────────┼────────────┤ 1.85vh
│      20 : 27 : 46    │ /MAIN SHELL\/ EMPTY \/ EMPTY \/ EMPTY \/ EMPTY \     │NET STATUS  │
│  ──────────────────  │┌────────────────────────────────────────────────────┐│STATE IP PNG│
│  2019 UPTIME TYP PWR ││                                                    ││────────────│
│  ──────────────────  ││                                                    ││WORLD VIEW  │
│  MFR   MODEL CHASSIS ││                 MAIN TERMINAL                      ││  LAT/LON   │
│  ──────────────────  ││             (65.0% W × 60.3% H)                    ││            │
│  CPU USAGE    Brand  ││       Chamfered: tr-clip & bl-clip (45°)           ││  ( 3D )    │
│  #1-2 [~~~~chart~~~] ││       Border: 0.18vh @ 50% accent                  ││  (GLOBE)   │
│  #3-4 [~~~~chart~~~] ││                                                    ││            │
│  TMP  SPD  MAX  TSK  ││                                                    ││────────────│
│  ──────────────────  ││                                                    ││NET TRAFFIC │
│  MEMORY  USING X/Y   ││                                                    ││TOTAL OUT/IN│
│  ::::::::::::::::::  ││                                                    ││[▲▲▲ UP ▲▲▲]│
│  :::: 40×11 dots ::  ││                                                    ││[─── 0.0 ──]│
│  SWAP [====|    ]0.2 ││                                                    ││[▼▼ DOWN ▼▼]│
│  ──────────────────  │└────────────────────────────────────────────────────┘│            │
│  TOP PROCESSES       │                                                      │            │
│  PID  NAME  CPU MEM  │                                                      │            │ ~63.0vh
├──────────────────────┴───────────────────┬──────────────────────────────────┴────────────┤
│[FILESYSTEM            /current/work/dir] │                                               │
│ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐      │  ESC  ` 1 2 3 4 5 6 7 8 9 0 - =  BACK         │
│ │dir│ │dir│ │fil│ │fil│ │fil│ │fil│  (S) │  TAB   Q W E R T Y U I O P [ ]  ┌───┐         │
│ └───┘ └───┘ └───┘ └───┘ └───┘ └───┘      │  CAPS   A S D F G H J K L ; ' \ │ENT│         │
│     (43.0vw × 25.5vh scroll grid)        │  SHIFT  < Z X C V B N M , . / SHF [↑]         │
│ Mount /path used 71% [████████████|    ] │  CTRL  FN  [     SPACEBAR     ] AG CT [←↓→]   │
│         (43.0vw × 30.0vh total)          │            (55.5vw × ~30.0vh total)           │
└──────────────────────────────────────────┴───────────────────────────────────────────────┘ 100.0vh
 0%                17%                      43.5%                         83%          100%
```

### 2.1 Exact Panel Dimensions & Positions (Standard 16:9)

| Region | Width | Height | Position / Margin | Z-Layer |
|---|---|---|---|---|
| **Root Viewport (`body`)** | `100vw` | `100vh` | `padding-top: 1.85vh` | 0 |
| **Left Column (`#mod_column_left`)** | `17.0%` (`17.5%` on 16:10) | `min 10%`, `max 96%` (flex space-between) | `left: -0.555vh`, `top: 2.5vh`, `padding: 1.39vh 1.39vh 0 1.39vh` | 1 |
| **Left Column Header** | `14.8%` | ~`1.5vh` | `top: 0.74vh`, `left: 0.555vh` | 2 |
| **Right Column (`#mod_column_right`)** | `17.0%` (`17.5%` on 16:10) | `min 10%`, `max 96%` | `right: -0.555vh`, `top: 2.5vh`, `padding: 1.39vh 1.39vh 0 1.39vh` | 1 |
| **Right Column Header** | `14.8%` | ~`1.5vh` | `top: 0.74vh`, `right: 0.555vh` | 2 |
| **Main Shell (`#main_shell`)** | `65.0%` | `60.3%` | Centered between columns; `padding: 0.74vh` | 1 |
| **Main Shell Header** | `66.0%` | ~`1.5vh` | `top: 0.74vh`, `left: 16.5vw` | 2 |
| **Filesystem (`#filesystem`)** | `43.0vw` | `30.0vh` | Bottom-left; `top: -0.925vh`, `margin-right: 0.5vw` | 1 |
| **Keyboard (`#keyboard`)** | `55.5vw` | ~`30.0vh` (5 rows × `5.28vh` + margins) | Bottom-right; `top: -0.925vh` | 1 |
| **Modals (`.modal_popup`)** | `min 38vh` (auto to content) | auto (tables capped at `60vh`) | Floating draggable overlay (`z: 500/1000/1500/2500`) | 3+ |

### 2.2 All 6 Layout Presets (Replacing `injectCSS`)

| Preset | Source Themes | Geometry Transformation |
|---|---|---|
| `Standard` | `tron`, `blade`, `nord`, `matrix`, `apollo`, `chalkboard`, `cyborg`, `interstellar`, `navy`, `red`, `tron-colorfilter`, `chalkboard-ligatures` | Default 3-column upper + 2-pane lower layout above |
| `NoType` | `tron-notype`, `apollo-notype`, `chalkboard-notype`, `navy-notype` | Hides `#keyboard`; `#filesystem` spans `left: 0`, `width: 100vw` |
| `Disrupted` | `tron-disrupted`, `navy-disrupted` | Both columns on left (`#mod_column_left` at left edge, `#mod_column_right` at `left: 28.5vh`); `#main_shell` shifted right (`left: 29vh`, `width: 65%`, or `60%` on 21:9) |
| `FullType` | `tron-fulltype` | Hides `#filesystem`; `#keyboard` spans `100vw`, key margin `0.8vh`, spacebar `53.5vh` |
| `TypeLeft` | `tron-typeleft` | Swaps bottom row: `#keyboard` at left (`right: 44vw`), `#filesystem` at right (`left: 55vw`) |
| `Focus` | `cyborg-focus` | `#main_shell` stretches to `height: 94.5%`, `top: 2.5vh`, `padding: 0.37vh`; `#filesystem` docked bottom-left `width: 17%` (no spacebar); `#keyboard` collapsed to single active-key indicator in bottom-right `width: 17%`; section title borders removed |

### 2.3 Aspect-Ratio Breakpoints (`extra_ratios.css`)

- **16:9 (default, ratio ~1.778)**: Baseline layout above.
- **16:10 (ratio ~1.600)**: Columns widen to `17.5%`; keyboard keys shrink to `2.5vw × 2.5vw`, spacebar `45vh`; netstat text `1.0vh`; conninfo canvas `10vh`.
- **21:9 / 64:27 (ratio ~2.370)**: Spacebar widens to `60vh`; Enter row1 `2.1vw`; globe canvas `85%`; conninfo canvas `8vh`.
- **4:3 & 5:4 (ratio ≤ 1.35)**: `#filesystem` hidden automatically; keyboard keys get `1vh` margin, spacebar `36vw`; module secondary sublabels fade out (`opacity: 0`); `mod_netstat` switches from 1×4 grid to 2×2 grid (`state | ping` over `ip`).

---

## 3. Background, Chrome & Geometric Primitives

### 3.1 Dot-Grid Background
- Active desktop background (`body`): Repeating `2.04vh × 2.04vh` tile filled with `--color_light_black` (`#05080d` in Tron), leaving a `0.19vh × 0.19vh` (`~2px` at 1080p) `--color_grey` (`#262828`) dot at every grid intersection.
- Solid mode (`body.solidBackground`, used during boot log & title flash): Solid `--color_light_black`.

### 3.2 Section Header Bar (`section > h3.title`)
- Font: `font_main`, `1.02vh`, uppercase two-column split: left label left-aligned (`49.4%`), right label right-aligned (`49.4%`, `white-space: nowrap`).
- Bottom hairline: `0.092vh` solid `rgba(r, g, b, 0.3)`.
- Downward corner ticks: `0.46vh` vertical hairlines at left and right ends pointing downward (`bottom: -0.555vh`).

### 3.3 Module Top Divider (Left & Right Column Widgets)
- Every widget (`Clock`, `Sysinfo`, `HardwareInspector`, `Cpuinfo`, `RAMwatcher`, `Toplist`, `Netstat`, `LocationGlobe`, `Conninfo`) draws:
  - Top horizontal line: `0.092vh` solid `rgba(r, g, b, 0.3)`.
  - Left & right **upward** corner ticks: `0.833vh` tall, extending upward from the top divider edges.

### 3.4 Chamfered / Augmented-UI Polygon Borders
eDEX-UI uses `augmented-ui v1.1.2` CSS `clip-path` polygons. ZERTA will render these natively as exact vector polygons:
- **Main Shell (`bl-clip tr-clip`)**: 45° diagonal clip on top-right and bottom-left corners (default chamfer size ~`20px` / `1.85vh`), `0.18vh` border in `rgba(r, g, b, 0.5)`, inner fill `--color_light_black`.
- **Info / Custom Modal (`tr-clip bl-clip`)**: `0.2vh` border in `rgb(r, g, b)`, `5px` inset fill `--color_light_black`.
- **Error Modal (`tr-clip bl-rect r-clip`)**: Bottom-left rectangular notch (`height: 3vh`, `width: 30%`), right clip, top accent bar `0.2vh solid --color_red`.
- **Warning Modal (`bl-clip tr-clip r-rect b-rect`)**: Right & bottom rectangular notches (`b-width: 20%`, `origin-x: 30%`), top accent bar `0.2vh solid --color_yellow`.

### 3.5 Scrollbar Styling
- Width: `8px`; track: `rgba(r, g, b, 0.4)` framed by `3px` `--color_light_black` border (yielding a thin `2px` center rail); thumb: solid `rgb(r, g, b)`.

---

## 4. Typography & Font Licensing Strategy

| Role | Original Font | Embedded License Found | ZERTA Default Font (Legally Clean) | User Override Support |
|---|---|---|---|---|
| `font_main` | United Sans Medium | **PROPRIETARY** (Copyright 2006 House Industries / Tal Leming — **NOT redistributable**) | **Saira Medium** (SIL OFL-1.1 — approved default squared industrial sans-serif) | Loads user-provided `.ttf`/`.otf` from `~/.config/zerta/fonts/` |
| `font_main_light` | United Sans Light | **PROPRIETARY** (House Industries — **NOT redistributable**) | **Saira Light** (SIL OFL-1.1 — approved default) | Same |
| `font_mono` | Fira Mono (`FuraMono NF`, v3.111) & Fira Code (v1.207) | **SIL OFL-1.1** (Redistributable!) | **Fira Mono** & **Fira Code** (SIL OFL-1.1, retained with attribution) | Same |

> **Approved Licensing Resolution:** ZERTA does **not** redistribute `united_sans_light.woff2` or `united_sans_medium.woff2`. **Saira** (`Saira Medium` / `Saira Light`, SIL OFL-1.1) is the official default UI typeface, retaining **Fira Code** and **Fira Mono** (SIL OFL-1.1) for terminal typography, with user font overrides loaded from `~/.config/zerta/fonts/`.

### Typography Hierarchy
- Boot Title `h1`: `10.0vh`, `font_main`
- Main Shell Greeting `h1`: `3.9vh`, `font_main` (username bold)
- Clock Digits: `4.0vh`, `font_main_light` (`1.5vh` for AM/PM)
- Modal Title `h1`: `4.0vh` (`2.3vh` at 60% opacity for version italic)
- Keyboard Primary Legends: `2.4vh` (`1.85vh` for modifier/edge keys, `1.67vh` for corner sub-legends)
- Module Section Headers (`h1`): `1.48vh`, `font_main_light`, `letter-spacing: 0.092vh`
- Module Subheaders / Values (`h2`, `i`): `1.20vh`–`1.40vh` (`opacity: 0.5` for muted metadata)
- Filesystem Item Labels: `1.30vh` (ellipsis truncation)
- Terminal Text: `15px` default (`settings.termFontSize`), `font_mono`, `lineHeight: 1.0`
- Panel Title Bars: `1.02vh`, `font_main`

---

## 5. Color System & Built-In Themes

### 5.1 Theme Token Schema
Every theme provides:
- `colors`: `r`, `g`, `b` (0–255 primary accent), `black`, `light_black` (primary surface bg), `grey` (grid dot color), optional `red`/`yellow` modal accents, optional explicit 16 ANSI overrides (`black`..`brightWhite`).
- `terminal`: `fontFamily`, `cursorStyle` (`block`|`underline`|`bar`), `foreground`, `background`, `cursor`, `cursorAccent`, `selection`, optional `colorFilter: Vec<ColorFilterOp>`.
- `globe`: `base`, `marker`, `pin`, `satellite`.
- `layout`: `LayoutPreset` (`Standard`, `NoType`, `Disrupted`, `FullType`, `TypeLeft`, `Focus`).

### 5.2 Terminal ANSI Color Filter Algorithm
When a theme does not explicitly specify an ANSI color slot (`black`..`brightWhite`), eDEX-UI starts from Tango base hex values (`#2e3436`, `#cc0000`, `#4e9a06`, `#c4a000`, `#3465a4`, `#75507b`, `#06989a`, `#d3d7cf`, `#555753`, `#ef2929`, `#8ae234`, `#fce94f`, `#729fcf`, `#ad7fa8`, `#34e2e2`, `#eeeeec`) and transforms each color:
- **Default filter**: `grayscale(base)` → `mix_rgb(gray, theme_rgb, weight=0.3)` (producing the signature cohesive monochrome-tinted terminal look seen in `screenshot_default.png`!).
- **Custom `colorFilter` pipeline**: Applies ordered ops (`negate`, `grayscale`, `lighten(f)`, `darken(f)`, `saturate(f)`, `desaturate(f)`, `whiten(f)`, `blacken(f)`, `fade(f)`, `opaquer(f)`, `rotate(deg)`, `mix(weight)`), e.g., `tron-colorfilter` applies `["rotate(180)", "saturate(0.5)", "mix(0.7)"]`.

### 5.3 Summary of All 21 Built-In Themes

| Theme Name | Primary RGB | Surface (`light_black`) | Grid (`grey`) | Terminal Font | Layout Preset | Special |
|---|---|---|---|---|---|---|
| `tron` (default) | `(170, 207, 209)` `#aacfd1` | `#05080d` | `#262828` | Fira Mono | Standard | Canonical theme |
| `tron-notype` | `(170, 207, 209)` | `#05080d` | `#262828` | Fira Mono | NoType | Full-width FS |
| `tron-disrupted` | `(170, 207, 209)` | `#05080d` | `#262828` | Fira Mono | Disrupted | Dual left columns |
| `tron-fulltype` | `(170, 207, 209)` | `#05080d` | `#262828` | Fira Mono | FullType | Full-width KB |
| `tron-typeleft` | `(170, 207, 209)` | `#05080d` | `#262828` | Fira Mono | TypeLeft | Swapped bottom |
| `tron-colorfilter` | `(170, 207, 209)` | `#05080d` | `#262828` | Fira Mono | Standard | Custom ANSI filter |
| `blade` | `(204, 94, 55)` `#cc5e37` | `#090B0A` | `#262827` | Fira Mono | Standard | Underline cursor |
| `apollo` / `-notype` | `(235, 235, 235)` | `#191919` | `#262828` | Fira Mono | Standard / NoType | Crisp monochrome |
| `chalkboard` / `-ligatures` / `-notype` | `(239, 240, 235)` | `#222430` | `#3d3f4d` | Fira Mono / Code | Standard / NoType | Slate palette |
| `cyborg` / `cyborg-focus` | `(95, 215, 215)` | `#0a3333` | `#034747` | Fira Code | Standard / Focus | Full ANSI + vivid globe |
| `interstellar` | `(3, 169, 244)` | `#dedede` | `#c0c0c0` | Fira Mono | Standard | Light mode theme |
| `matrix` | `(0, 143, 17)` | `#090B0A` | `#0f1f0f` | Fira Mono | Standard | Classic green |
| `navy` / `-disrupted` / `-notype` | `(20, 119, 205)` | `#222430` | `#262828` | Fira Mono | Std / Disr / NoType | Deep blue |
| `nord` | `(216, 222, 233)` | `#2E3440` | `#4c566a` | Fira Mono | Standard | Nord ANSI palette (fixes `bright*` keys) |
| `red` | `(204, 0, 34)` | `#090B0A` | `#262828` | Fira Mono | Standard | Crimson accent |

---

## 6. Widget-by-Widget Visual Specification

### 6.1 Main Shell Tabs (`#main_shell_tabs`)
- 5 equal-width tabs spanning full top edge of `#main_shell` (`border-bottom: 0.18vh solid rgba(r,g,b,0.5)`).
- Each tab polygon is a parallelogram slanted at **35°** (`dx = height * tan(35°) ≈ 0.70 * height`), separated by `0.18vh` slanted lines at `0.5` opacity.
- Inactive tab: fill `--color_light_black`, text `rgb(r, g, b)`, regular weight, labels `EMPTY` or `#N - <proc>`.
- Active tab: fill `rgb(r, g, b)`, text `--color_light_black`, bold weight, slightly expanded (`scale(1.2)` visual prominence).

### 6.2 Left Column Widgets
1. **Clock (`7.41vh` height)**: Centered monospaced character slots (`width: 2.3vh`, `margin: 0 0.2vh`; colon `width: 2.5vh`, `margin: 0 0.3vh`).
2. **Sysinfo (`5.556vh` height)**: 4 flex columns (`Year / MON DD`, `UPTIME / DdHH:MM`, `TYPE / linux`, `POWER / status`); top label `opacity: 0.5`, bottom value `opacity: 1.0`.
3. **Hardware Inspector**: 3 evenly spaced columns (`MANUFACTURER`, `MODEL`, `CHASSIS`), top `1.3vh` full opacity, bottom `1.3vh` `opacity: 0.5`.
4. **CPU Usage**:
   - Title `CPU USAGE` left + CPU model name right (`1.20vh`, `opacity: 0.5`, max 30 chars).
   - 2 chart rows: left label `# 1 - N/2` + `Avg. XX%` (`24%` width), right streaming graph (`76%` width, `4.167vh` height, top & bottom dashed `0.092vh` borders at `0.3` opacity).
   - Per-core traces: `1.7px` stroke in `rgb(r, g, b)`, Y-range `[0, 100]`, horizontal scroll `50 ms/pixel`.
   - Footer: 4 centered columns (`TEMP`, `SPD`, `MAX`, `TASKS`) separated above by dashed `0.092vh` line.
5. **Memory (`RAMwatcher`)**:
   - Title `MEMORY` left + `USING X.X OUT OF Y.Y GiB` right.
   - **40 columns × 11 rows = 440 rectangular dots** (`width: 0.2vh`, `height: 0.25vh`, `gap: 0.23vh`), column-major layout, randomly permuted index assignment. Opacities: Active `1.0`, Available/Cached `0.3`, Free `0.1`.
   - Swap row: 3-column grid `15%` (`SWAP`) / `65%` (bar track `0.25vh` height @ `0.4` alpha, fill `0.4vh` height @ `1.0` alpha, right vertical tick `0.1vh` @ `0.8` alpha) / `20%` (`X.X GiB` right-aligned `0.5` alpha).
6. **Top Processes (`Toplist`)**:
   - Title `TOP PROCESSES` left + `PID | NAME | CPU | MEM` right.
   - 5 rows (`1.50vh`): PID | Bold truncated Name (`7vw`) | CPU% right-aligned (`2.4vw`) | MEM% right-aligned (`2.4vw`). Pointer cursor on hover; click launches Active Processes modal.

### 6.3 Right Column Widgets
1. **Network Status (`Netstat`)**:
   - Title `NETWORK STATUS` left + `Interface: <iface>` right.
   - 4-column grid: `STATE` (col 1), `IPv4` (cols 2–3), `PING` (col 4). Labels `opacity: 0.5`, values `1.0`.
2. **World View (`LocationGlobe`)**:
   - Title `WORLD VIEW` left + `GLOBAL NETWORK MAP` right; subheader `ENDPOINT LAT/LON` (`0.5` alpha) + `lat, lon` right.
   - Square 3D viewport (`width: 109%` of column inner width, `aspect 1:1`, `margin-top: -1.5vh`).
   - **3D Scene Geometry & Shaders**:
     - Sphere radius `R = 500.0`, 3,937 tiles from `grid.json` (3,934 hexagons + 3 pentagons → 15,745 triangles).
     - Tile colors: slight hue/shade jitter around `theme.globe.base` (or accent when `#000000` is darkened/lit as in reference; note in `encom-globe.js` `pusherColor("#000000").hueSet()` produces light grayscale/accent tints — ZERTA will verify exact color match against `screenshot_default.png`!).
     - Perspective camera: `FOV = 50°`, `scale = 1.1`, `cameraDistance = 1700 / 1.1 = 1545.45`, `viewAngle = 0.630 rad`, orbiting continuously at `2π / 45s`.
     - Depth fog: `smoothstep(cameraDistance, cameraDistance + 300.0, depth)` fading back hemisphere into `--color_light_black`.
     - Intro sweep (`2000ms`): 60 arc lines rotating around Y-axis while tiles pop in by longitude at `1.10×R` (`0.3` alpha) and settle to `1.0×R` (`1.0` alpha) over `200ms`.
     - 6 orbiting satellites (`constellation`, altitudes `1.3..1.7`).
     - Local endpoint marker + radial pin (`1.0..1.2×R`) + active `ESTABLISHED` connection pins.
     - Offline state: globe dimmed to `0.3` opacity + centered `2vh` `OFFLINE` overlay.
3. **Network Traffic (`Conninfo`)**:
   - Title `NETWORK TRAFFIC` left + `UP X.XX DOWN Y.YY` right; subheader `TOTAL` + `XX OUT, YY IN` right.
   - Two stacked canvases, each `8.7vh` tall:
     - Top (Upload): `minValue = 0`, `maxValue = max_rate`, dashed top hairline, solid `0.139vh` center axis at `0.4` alpha.
     - Bottom (Download): `maxValue = 0`, `minValue = -max_rate`, dashed bottom hairline.
     - Grid lines: vertical every `5000ms` at `70 ms/px`, 3 vertical sections, `rgba(r,g,b,0.4)`, `10px` numeric scale labels (`0.00`, `±max`) at right edge.
     - Offline state: `0.3` opacity + centered `OFFLINE`.

### 6.4 Bottom Panels
1. **Filesystem (`43vw × 30vh`)**:
   - Header `FILESYSTEM` + current path (prepended `dotfiles hidden - ` when active).
   - Scroll area `43vw × 25.5vh`:
     - Grid mode: auto-fill tiles `8.5vh × 8.5vh`, `1vh` gap, `5vh` SVG icon (`4vh` for `showDisks`/`up`), `1.3vh` centered filename.
     - List mode: `2vh` rows, `0.5vh` gap, `2vh` SVG icon, Name `32%` left, Type `15%` right, Size `10%` right, Modified `38%` right.
     - Disks mode: double border `0.4vh double rgba(r,g,b,0.8)`, centered icons (`max-width: 8vw`), footer replaced by full-width `3.2vh` `EXIT DISPLAY` button.
   - Footer space bar: `30%` text (`Mount <path> used XX%`) + `70%` progress bar (`0.7vh` height, right tick `0.1vh × 1.7vh`, scanning `1.7s` animation while loading).
2. **Virtual Keyboard (`55.5vw × ~30vh`)**:
   - 5 rows (`height: 5.28vh`, vertical margin `0.46vh`), last row offset `left: 2.4vh`.
   - Standard key: `2.7vw × 2.7vw` (`margin: 0 0.46vh`, `border-radius: 0.46vh`, transparent idle background/border!).
   - Edge keys (`ESC`, `BACK`, `TAB`, `CAPS`, `SHIFT`, `CTRL`, `FN`, etc.): `width: 8.33vh`.
   - Spacebar: `47.68vh × 3.52vh` with `0.19vh solid rgba(r,g,b,0.5)` border.
   - Split ISO Enter: `row_1` upper half (`9.72vh` wide, bordered, sharp bottom-right corner) joined seamlessly with `row_2` lower stem (`7.78vh × 6.389vh`, `top: -0.37vh`, `right: -1vh`, top border masked in `--color_light_black` when idle, accent when active).
   - Key active state: solid fill `rgb(r, g, b)` (inverted text `--color_light_black`); release `blink` flashes 100ms.
   - CapsLock / Fn locked active: persistent solid accent fill with black text.
   - Password Mode: `opacity: 0.5`, suppresses active/blink fills.

---

## 7. Animation & Choreography Specification

| Sequence | Duration / Timing | Exact Behavior | Audio Cue |
|---|---|---|---|
| **1. Boot Log** | Variable (~2.5s total): line 2–4 `500ms`, lines 5–24 `30ms`, line 25 `400ms`, line 42 `300ms`, lines 43–82 `25ms`, tail `300ms`, default `(1 - i/1000)^3 * 25ms` | Monospace `1.4vh` bottom-anchored scrolling log (`boot_log.txt`, rebranded ZERTA, Arch Easter egg at line 83) | `stdout.wav` per line; `granted.wav` on `Boot Complete` |
| **2. Title Glitch** | `400ms` pause → `300ms` fade-in → `200ms` grid → `100ms` solid → `300ms` accent-fill flash → `100ms` border-box flash → `500ms` **derezzer glitch** → `1000ms` settle | Centered `10vh` `ZERTA` heading; glitch splits clip-path at 40% height: top oscillates `X: -1%..-5%`, bottom oscillates `X: +1%..+3%` every `50ms` alternating | `theme.wav` |
| **3. Shell Expand** | `500ms` width `0%→65%` → `700ms` height `0%→60.3%` (`cubic-bezier(0.85, 0.5, 0.85, 0.5)`) | Main shell container expands horizontally then vertically, title fades in | `expand.wav` |
| **4. Greeter & Keyboard Wipe** | `1000ms` visible + `500ms` fade (`cubic-bezier(0.4, 0, 1, 1)`) | `Welcome back, <user>` fades in/out; 5 keyboard rows sweep `0→100%` width with staggered delays (`0.3s, 0.2s, 0s, 0.25s, 0.2s`) and `170%→100%` brightness flash | `keyboard.wav` |
| **5. Side Column Stagger** | 1 module pair every `500ms` (`500ms` opacity fade each) | Left & right column widgets reveal top-to-bottom simultaneously | `panels.wav` per pair |
| **6. Globe Intro Sweep** | `2000ms` after globe init | 60 sweep lines orbit while 3,937 hex tiles drop in radially by longitude | `scan.wav` |
| **7. Filesystem Stagger** | `30ms` per visible entry (`200ms` opacity fade) | Entries materialize sequentially | `folder.wav` |
| **8. Micro-interactions** | Key blink `100ms`; Modal close blink `100ms`; Progress bar width `500ms` | Crisp sci-fi tactile response | `stdin.wav`, `granted.wav`, `denied.wav`, `info.wav`, `alarm.wav`, `error.wav` |

---
name: MusicPlayer
description: "Apple iOS 27 / macOS Tahoe 26 Clear Liquid Glass desktop audio player with sheer refractive optics, corner-weighted specular rims, botanical jade accents, unified recessed header search, and non-covering external Liquid Glass artwork hover frames."
colors:
  botanical-jade: "#1a7d5e"
  botanical-jade-hover: "#1d8464"
  botanical-jade-text: "#166f53"
  botanical-jade-dark: "#1c8162"
  botanical-jade-dark-hover: "#1d8565"
  botanical-jade-dark-text: "#5ec9a4"
  lyric-sung-start-light: "#0f5c44"
  lyric-sung-tip-light: "#239671"
  lyric-unsung-light: "rgb(19 28 25 / 0.62)"
  lyric-sung-start-dark: "#35a882"
  lyric-sung-tip-dark: "#9df0d2"
  lyric-unsung-dark: "rgb(242 248 245 / 0.60)"
  jade-wash-light: "rgb(26 142 104 / 0.11)"
  jade-wash-dark: "rgb(34 118 90 / 0.24)"
  row-solid-light: "#e5f4ee"
  row-solid-dark: "#16352f"
  daylight-porcelain: "#fafcfb"
  ink-pine: "#131c19"
  muted-sage: "#495753"
  clear-sub-light: "#35413d"
  pure-white: "#ffffff"
  glass-sheer-light: "rgb(255 255 255 / 0.54)"
  glass-rim-light: "rgb(255 255 255 / 0.98)"
  glass-frame-light: "rgb(255 255 255 / 0.68)"
  control-well-light: "rgb(53 98 84 / 0.085)"
  hover-wash-light: "rgb(18 63 49 / 0.065)"
  rail-light: "rgb(37 74 62 / 0.20)"
  obsidian-canvas: "#0d1214"
  solid-surface-dark: "#172225"
  ink-mint-snow: "#f2f8f5"
  muted-eucalyptus: "#a4b6b0"
  clear-sub-dark: "#d2e0da"
  glass-sheer-dark: "rgb(255 255 255 / 0.11)"
  glass-rim-dark: "rgb(255 255 255 / 0.62)"
  row-glass-dark: "rgb(172 248 220 / 0.13)"
  row-rim-dark: "rgb(218 255 242 / 0.52)"
  glass-frame-dark: "rgb(255 255 255 / 0.18)"
  glass-frame-rim-dark: "rgb(252 255 254 / 0.82)"
  control-well-dark: "rgb(211 247 235 / 0.085)"
  hover-wash-dark: "rgb(208 248 231 / 0.075)"
  rail-dark: "rgb(210 242 226 / 0.24)"
  alert-vermilion: "#c63626"
  alert-coral-dark: "#ff7b66"
  ambient-mint: "#88d8be"
  ambient-sky: "#94d2e3"
  ambient-dew: "#b2e2cc"
  ambient-mint-dark: "#2b6b5e"
  ambient-sky-dark: "#2a5875"
  ambient-dew-dark: "#255d52"
typography:
  headline:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "22px"
    fontWeight: 650
    lineHeight: 1.5
    letterSpacing: "0.01em"
  headline-compact:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "19px"
    fontWeight: 650
    lineHeight: 1.5
    letterSpacing: "0.01em"
  immersive-title:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "18px"
    fontWeight: 650
    lineHeight: 1.5
  lyric-active:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "24px"
    fontWeight: 680
    lineHeight: 1.42
  lyric-plain:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "16px"
    fontWeight: 500
    lineHeight: 1.65
  title:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "14px"
    fontWeight: 600
    lineHeight: 1.5
    fontFeature: '"tnum"'
  body:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.5
    fontFeature: '"tnum"'
  ui:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.5
    fontFeature: '"tnum"'
  label:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "12px"
    fontWeight: 600
    lineHeight: 1.5
    fontFeature: '"tnum"'
  caption:
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif'
    fontSize: "11px"
    fontWeight: 400
    lineHeight: 1.5
    fontFeature: '"tnum"'
rounded:
  match: "4px"
  lyric: "10px"
  row: "12px"
  art: "13px"
  row-active: "14px"
  surface: "24px"
  dock: "26px"
  circle: "50%"
  pill: "999px"
spacing:
  xs: "6px"
  sm: "10px"
  md: "12px"
  lg: "14px"
  xl: "28px"
  gutter: "clamp(14px, 2.25vw, 32px)"
  column-gap: "clamp(12px, 2vw, 28px)"
  immersive-gap: "clamp(16px, 3vh, 26px)"
  immersive-player-gap: "clamp(10px, 1.8vh, 14px)"
  row-height: "46px"
  header-clearance: "74px"
  heading-height: "36px"
  dock-clearance: "112px"
components:
  button-primary:
    backgroundColor: "{colors.botanical-jade}"
    textColor: "{colors.pure-white}"
    typography: "{typography.ui}"
    rounded: "{rounded.pill}"
    height: "34px"
    padding: "0 15px"
  button-primary-hover:
    backgroundColor: "{colors.botanical-jade-hover}"
    textColor: "{colors.pure-white}"
    rounded: "{rounded.pill}"
  button-primary-dark:
    backgroundColor: "{colors.botanical-jade-dark}"
    textColor: "{colors.pure-white}"
    rounded: "{rounded.pill}"
  button-play:
    backgroundColor: "{colors.botanical-jade}"
    textColor: "{colors.pure-white}"
    rounded: "{rounded.pill}"
    width: "42px"
    height: "42px"
  button-play-immersive:
    backgroundColor: "{colors.botanical-jade}"
    textColor: "{colors.pure-white}"
    rounded: "{rounded.pill}"
    width: "54px"
    height: "54px"
  button-icon-control:
    backgroundColor: "{colors.control-well-light}"
    textColor: "{colors.ink-pine}"
    rounded: "{rounded.pill}"
    width: "34px"
    height: "34px"
  button-icon-ghost:
    textColor: "{colors.ink-pine}"
    rounded: "{rounded.pill}"
    width: "34px"
    height: "34px"
  button-icon-ghost-hover:
    backgroundColor: "{colors.hover-wash-light}"
  button-glass-control:
    backgroundColor: "{colors.glass-sheer-light}"
    textColor: "{colors.ink-pine}"
    rounded: "{rounded.pill}"
    width: "44px"
    height: "44px"
  art-trigger:
    backgroundColor: "{colors.daylight-porcelain}"
    textColor: "{colors.botanical-jade-text}"
    rounded: "{rounded.art}"
    width: "52px"
    height: "52px"
  range-slider:
    backgroundColor: "{colors.rail-light}"
    rounded: "{rounded.pill}"
    height: "26px"
  header-search:
    backgroundColor: "{colors.control-well-light}"
    textColor: "{colors.ink-pine}"
    typography: "{typography.ui}"
    rounded: "{rounded.pill}"
    height: "34px"
    padding: "0 6px 0 11px"
  match-highlight:
    backgroundColor: "{colors.jade-wash-light}"
    textColor: "{colors.botanical-jade-text}"
    rounded: "{rounded.match}"
    padding: "0 1px"
  glass-header:
    backgroundColor: "{colors.glass-sheer-light}"
    textColor: "{colors.ink-pine}"
    typography: "{typography.ui}"
    rounded: "{rounded.pill}"
    height: "54px"
    padding: "0 9px"
  glass-dock:
    backgroundColor: "{colors.glass-sheer-light}"
    textColor: "{colors.ink-pine}"
    rounded: "{rounded.dock}"
    height: "86px"
    padding: "0 12px"
  track-row:
    textColor: "{colors.muted-sage}"
    typography: "{typography.ui}"
    rounded: "{rounded.row}"
    height: "46px"
    padding: "0 18px 0 8px"
  track-row-active:
    backgroundColor: "{colors.jade-wash-light}"
    textColor: "{colors.botanical-jade-text}"
    rounded: "{rounded.row-active}"
    height: "46px"
    padding: "0 18px 0 8px"
  scanning-pill:
    backgroundColor: "{colors.jade-wash-light}"
    textColor: "{colors.botanical-jade-text}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "4px 10px"
  glass-alert:
    backgroundColor: "{colors.glass-sheer-light}"
    textColor: "{colors.ink-pine}"
    typography: "{typography.ui}"
    rounded: "{rounded.surface}"
    padding: "5px 6px 5px 15px"
  immersive-view:
    backgroundColor: "{colors.daylight-porcelain}"
    textColor: "{colors.ink-pine}"
    typography: "{typography.immersive-title}"
  immersive-hero-art:
    backgroundColor: "{colors.daylight-porcelain}"
    textColor: "{colors.botanical-jade-text}"
    rounded: "{rounded.dock}"
    size: "clamp(220px, min(57vh, 100vh - 216px, 78vw), 460px)"
  lyrics-panel:
    textColor: "{colors.ink-pine}"
    typography: "{typography.lyric-active}"
    rounded: "{rounded.lyric}"
    padding: "6px 10px"
---

# Design System: MusicPlayer

## Overview

**Creative North Star: "The Luminous Jade Optical Deck"**

MusicPlayer translates Apple's iOS 27 and macOS Tahoe 26 Clear Liquid Glass paradigm into a calm, directory-first desktop music player. Detached crystal-clear glass capsules—a pill navigation bar at the top (housing directory controls, live track counts, a unified recessed search capsule, and appearance cycling), a rounded-squircle player dock at the bottom, circular Immersive transport orbs, and transient alert pills—float cleanly above an uninterrupted daylight porcelain (`#fafcfb`) or deep obsidian (`#0d1214`) canvas swept by sculpted, silky botanical ambient light fields. As listeners browse or filter large local folders, rows soften subtly behind translucent chrome via an under-glass scroll mask and feathered scrims while boosted Clear-glass ink keeps every label effortless to scan.

The material language commits solely to optically authentic Clear Liquid Glass—there is no Tinted switcher and no uniform opaque perimeter outline. Every glass surface pairs an ultra-sheer top-to-bottom lens gradient (`11%`–`3.5%` dark / `54%`–`11%` light) and live `backdrop-filter` refraction (`blur(22px–24px) saturate(210%)`) with a `1.25px` `mask-composite: exclude` corner-weighted directional specular border (brightest along the `135deg` top-left and bottom-right curves, tapering whisper-thin along straight edges) and a soft inner glass-wall caustic glow. Resting track rows stay flat on the canvas while the active playing track floats in a translucent botanical-jade Liquid Glass pill (`14px` radius, `blur(18px) saturate(195%)`) sharing the same directional specular rim physics.

Interaction moves smoothly between library operation and chrome-free Immersive Mode without ever covering or dimming album artwork: hovering or focusing either the `52px` dock cover or the enlarged `26px`-rounded Immersive hero cover keeps the artwork image at full `opacity: 1` inside a dedicated `.cover-media` clip layer (`z-index: 1`), while projecting a genuine refractive Liquid Glass border frame strictly **outside** the cover (`5px` external outset on dock, `8px` on hero) composed of a live `backdrop-filter` glass ring (`::before`, `z-index: 0`) and a `1.5px` masked corner-weighted outer specular rim (`::after`, `z-index: 2`). Entering Immersive Mode uses a two-stage `ease-in-out` choreography (`380ms` overlay fade with gentle `immersive-enter` content lift): the album cover always arrives centered first; tracks without lyrics stay centered with zero secondary shift, while lyric-bearing tracks smoothly glide the cover right (`420ms ease-in-out`) as unboxed, feathered scrolling lyrics unfold on the left (`360ms` after a `60ms` stagger), sweeping each active synchronized line in a continuous botanical-jade gradient (`--lyric-p` at `60fps`). Exiting takes a calm, direct single-stage `380ms ease-out` fade of the entire Immersive sheet—freezing the current layout, cover position, lyrics, and active phrase sweep in place with zero recentering glide while easing the library shell back into focus—and snaps cleanly back to centered before the next entrance.

**Key Characteristics:**
- Optically authentic Clear-only Apple iOS 27 / macOS Tahoe 26 Liquid Glass surfaces using sheer lens interiors, `1.25px` masked corner-weighted directional specular rims (`mask-composite: exclude`), and soft inner glass-wall caustics—zero uniform gray wire borders or murky dark-slate slabs.
- Sculpted silky ambient light fields (`17%` light / `25%` dark opacity) flowing subtly behind floating chrome over a luminous `#fafcfb` porcelain or deep `#0d1214` obsidian canvas, tinted dynamically by embedded album artwork.
- Fresh, non-glaring botanical jade-green accent (`#1a7d5e` fill / `#166f53` text light; `#1c8162` fill / `#5ec9a4` text dark) across primary controls, active playback, progress fills, and keyboard focus rings.
- Symmetrical non-covering external Liquid Glass hover border (`5px` dock / `8px` hero outset with live `backdrop-filter` ring and `1.5px` directional outer specular rim) that never veils, dims, or overlays the album artwork (`opacity: 1` always).
- Automatic System, Light, and Dark appearance cycling with solid `prefers-reduced-transparency: reduce` fallbacks (`1px solid var(--rail)`, zero blur) and calm `prefers-reduced-motion: reduce` alternatives (`160ms` opacity-only fades, no scaling).

## Colors

A crisp pine-tinted daylight porcelain and deep obsidian neutral system illuminated by silky ambient light fields, sheer refractive optical glass tokens, and a single calm botanical jade-green accent.

### Primary
- **Botanical Jade** (`#1a7d5e`): Light-mode interactive fill for the directory picker CTA, circular play/pause buttons in both the dock and Immersive Mode, and dock slider progress rails (`5.07:1` contrast with pure white). A subtle `4%` dark glaze rests over primary buttons and lifts on hover.
- **Botanical Jade Hover** (`#1d8464`): Slightly luminous light-mode hover fill on primary jade buttons once the resting glaze clears (`4.63:1` with white).
- **Botanical Jade Text** (`#166f53`): Contrast-calibrated light-mode ink, icon, keyboard focus-ring, and Immersive timeline progress accent (`5.94:1` on daylight porcelain), applied to active track indices and titles, active playback mode icons, live scanning pills, empty-state record emblems (`wave`), and idle dock music-note wells (`.art:not(.art-trigger)`).
- **Botanical Jade Dark** (`#1c8162`): Dark-mode interactive fill for primary buttons (`4.81:1` with pure white).
- **Botanical Jade Dark Hover** (`#1d8565`): Dark-mode hover fill on primary jade buttons when the resting glaze lifts (`4.57:1` with white).
- **Botanical Jade Dark Text** (`#5ec9a4`): High-luminance mint-jade dark-mode text, icon, focus-ring, and slider progress accent (`9.31:1` on obsidian), giving active track cues and progress tracks crisp visibility over dark glass.
- **Lyric Sweep Light Stops** (`#0f5c44` -> `#166f53` -> `#239671` over `rgb(19 28 25 / 0.62)`): Light-mode botanical-jade active-lyric gradient sweep progressing from deep pine-jade (`lyric-sung-start-light`) through calibrated jade ink (`botanical-jade-text`) to a fresh luminous mint tip (`lyric-sung-tip-light`), feathering softly (`7%` blend band) into crisp neutral unsung pine ink (`lyric-unsung-light`, `4.83:1` over porcelain, brighter than `0.52` neighbors).
- **Lyric Sweep Dark Stops** (`#35a882` -> `#5ec9a4` -> `#9df0d2` over `rgb(242 248 245 / 0.60)`): Dark-mode botanical-jade active-lyric gradient sweep moving from rich emerald (`lyric-sung-start-dark`) through mint-jade ink (`botanical-jade-dark-text`) to a pale mint leading crest (`lyric-sung-tip-dark`), feathering softly into legible unsung mint-snow ink (`lyric-unsung-dark`, `6.77:1` over obsidian, brighter than `0.52` neighbors).
- **Active-Row Match Highlight Ink (`--match-active`)**: Reuses `lyric-sung-start-light` (`#0f5c44`, `5.39:1` min over light active-pill `--selection`) and `lyric-sung-tip-dark` (`#9df0d2`, `6.13:1` min over dark active-pill `--selection`) inside `<mark class="match">` on the active playing track row, while resting-row matches pair `botanical-jade-text` / `botanical-jade-dark-text` with `jade-wash` and unplayable failed-row matches step back to `muted-sage` / `muted-eucalyptus` over `hover-wash`.
- **Jade Wash Light** (`rgb(26 142 104 / 0.11)`): Light-mode translucent jade surface wash for scanning status pills, Immersive circular glass button lower caustic glow, idle dock music-note well (`.art:not(.art-trigger)`), and empty-library `.record` disc.
- **Jade Wash Dark** (`rgb(34 118 90 / 0.24)`): Dark-mode translucent jade wash for scanning badges and circular button lower caustic glow.
- **Row Solid Light** (`#e5f4ee`): Light-mode opaque reduced-transparency fallback fill for the active track row, idle dock music-note well (`.art:not(.art-trigger)`), and `.buffering` status pill.
- **Row Solid Dark** (`#16352f`): Dark-mode opaque reduced-transparency fallback fill for the active track row, idle dock music-note well (`.art:not(.art-trigger)`), and `.buffering` status pill.

### Neutral & Optical Glass
- **Daylight Porcelain** (`#fafcfb`): Crisp luminous light-mode full-bleed canvas, Immersive Mode backdrop, cover media backing, reduced-transparency solid glass fallback, scroll-edge fade base (`72%`), and scrolled column-header scrim base (`72%`).
- **Ink Pine** (`#131c19`): Light-mode primary text for track titles, headings, Immersive titles, and active control icons (`16.87:1` on daylight porcelain).
- **Muted Sage** (`#495753`): Light-mode secondary text for artist, album, duration, column headers, empty-state guidance, and Immersive artist/album lines on the open canvas (`7.35:1`).
- **Clear Sub Light** (`#35413d`): Deepened light-mode secondary text automatically substituted inside the Clear Liquid Glass header and player dock (`10.32:1` on porcelain) so metadata stays crisp over sheer refractive glass.
- **Pure White** (`#ffffff`): Foreground on primary jade buttons, light-mode slider thumb interior, and optical specular highlight base.
- **Glass Sheer Light** (`rgb(255 255 255 / 0.54)`): Top refraction stop of the light-mode sheer lens fill (`linear-gradient(172deg, rgb(255 255 255 / .54), rgb(255 255 255 / .18) 38%, rgb(255 255 255 / .11) 70%, rgb(244 252 249 / .38))`), leaving the capsule center crystalline while catching light along top and bottom walls.
- **Glass Rim Light** (`rgb(255 255 255 / 0.98)`): Top-left corner specular highlight of the `135deg` masked light glass rim, tapering through `rgb(20 68 54 / .09)` along straight mid-edges back to `rgb(255 255 255 / .92)` at bottom-right.
- **Glass Frame Light** (`rgb(255 255 255 / 0.68)`): Luminous top-left stop of the light-mode external cover hover glass ring (`linear-gradient(145deg, rgb(255 255 255 / .68), rgb(255 255 255 / .24) 48%, rgb(224 248 239 / .52))`).
- **Control Well Light** (`rgb(53 98 84 / 0.085)`): Recessed translucent fill gradient base for circular utility buttons (refresh, appearance cycle, alert dismiss), and the translucent base layer beneath `.record` and `.art:not(.art-trigger)`'s radial jade wash and specular glint.
- **Hover Wash Light** (`rgb(18 63 49 / 0.065)`): Gentle pointer-hover fill for resting track rows and ghost buttons, and `1px` hairline divider beneath scrolled column headers.
- **Rail Light** (`rgb(37 74 62 / 0.20)`): Unfilled timeline/volume track, thin custom scrollbar thumb, and reduced-transparency hairline border in light mode.
- **Obsidian Canvas** (`#0d1214`): Deep cool-charcoal dark-mode full-bleed canvas, Immersive Mode backdrop, cover media backing, dark slider thumb interior, and scroll-edge fade base (`78%`).
- **Solid Surface Dark** (`#172225`): Opaque dark-mode fallback surface for floating Clear glass capsules, alerts, Immersive circular controls, and external hover border frames when `prefers-reduced-transparency: reduce` is enabled.
- **Ink Mint Snow** (`#f2f8f5`): Dark-mode primary ink for track titles, headings, and controls (`17.53:1` on obsidian).
- **Muted Eucalyptus** (`#a4b6b0`): Dark-mode secondary ink for table metadata, durations, and inactive mode icons (`8.89:1`).
- **Clear Sub Dark** (`#d2e0da`): Brightened dark-mode secondary ink automatically applied inside sheer dark Liquid Glass header and player dock surfaces (`13.6:1` on obsidian).
- **Glass Sheer Dark** (`rgb(255 255 255 / 0.11)`): Top refraction stop of the ultra-sheer dark lens fill (`linear-gradient(172deg, rgb(255 255 255 / .11), rgb(210 242 232 / .035) 38%, rgb(16 28 28 / .06) 72%, rgb(195 245 228 / .085))`), preventing murky gray slabs while allowing ambient light and scrolled depth to refract cleanly.
- **Glass Rim Dark** (`rgb(255 255 255 / 0.62)`): Top-left corner specular highlight of the `135deg` masked dark glass rim, tapering to whisper-thin `rgb(255 255 255 / .045)` on straight spans and rising to `rgb(240 255 249 / .46)` at bottom-right.
- **Row Glass Dark** (`rgb(172 248 220 / 0.13)`): Luminous top-left stop of the dark active playing track pill fill (`linear-gradient(172deg, rgb(172 248 220 / .13), rgb(28 130 98 / .10) 48%, rgb(135 234 200 / .07))`).
- **Row Rim Dark** (`rgb(218 255 242 / 0.52)`): Corner specular highlight of the dark active track pill's masked directional rim (`linear-gradient(135deg, rgb(218 255 242 / .52), rgb(94 201 164 / .22) 24%, rgb(255 255 255 / .04) 50%, rgb(94 201 164 / .18) 76%, rgb(206 252 236 / .38))`).
- **Glass Frame Dark** (`rgb(255 255 255 / 0.18)`): Top-left stop of the dark external cover hover glass ring (`linear-gradient(145deg, rgb(255 255 255 / .18), rgb(206 244 230 / .07) 48%, rgb(176 238 218 / .16))`).
- **Glass Frame Rim Dark** (`rgb(252 255 254 / 0.82)`): Crisp corner specular highlight tracing the `1.5px` masked outer perimeter of the dark external cover hover glass ring, tapering to `rgb(255 255 255 / .06)` along straight spans.
- **Control Well Dark** (`rgb(211 247 235 / 0.085)`): Recessed dark-mode fill gradient base for circular utility buttons, and the translucent base layer beneath `.record` and `.art:not(.art-trigger)`'s radial jade wash and specular glint.
- **Hover Wash Dark** (`rgb(208 248 231 / 0.075)`): Subtle dark-mode hover wash for resting track rows and ghost buttons.
- **Rail Dark** (`rgb(210 242 226 / 0.24)`): Unfilled dark-mode slider track, scrollbar thumb, and reduced-transparency hairline border.

### Semantic & Ambient
- **Alert Vermilion** (`#c63626`): Light-mode error icon color inside floating alerts and unplayable-track indicators in the index column, paired with a `7.5%` warm warning wash (`rgb(210 75 44 / 0.075)`) on alert capsules.
- **Alert Coral Dark** (`#ff7b66`): Dark-mode error and unplayable-track icon color, paired with an `8%` coral warning wash (`rgb(255 107 68 / 0.08)`).
- **Ambient Mint** (`#88d8be`), **Ambient Sky** (`#94d2e3`), **Ambient Dew** (`#b2e2cc`): Sculpted silky light-mode ambient ribbon trio sweeping across top-left, right-upper, and bottom-left viewport zones at `17%` opacity so floating Clear Liquid Glass refracts calm luminous depth until replaced by album-art midtone bands.
- **Ambient Mint Dark** (`#2b6b5e`), **Ambient Sky Dark** (`#2a5875`), **Ambient Dew Dark** (`#255d52`): Deep dark-mode silky ambient ribbon trio operating at `25%` opacity behind obsidian glass.

### Named Rules
**The Botanical Jade Voice Rule.** Botanical jade (`#1a7d5e` / `#1c8162` fills, `#166f53` / `#5ec9a4` text and focus cues) is the sole interactive accent across primary actions, active playback, timeline progress, and keyboard focus; surrounding chrome and metadata remain pine-tinted porcelain or obsidian so active state reads calmly without glare.

**The Clear-Glass Ink Boost Rule.** Secondary metadata inside the sheer Clear Liquid Glass header and player dock automatically steps to higher-contrast ink (`#35413d` light / `#d2e0da` dark) while scrolled rows attenuate gently (`5.5%` under-glass scroll mask) so paths, track counts, and timestamps stay effortless to read over transparent glass.

**The Sculpted Ambient Refraction Rule.** Three overlapping ringed radial ambient ribbons (`17%` light / `25%` dark opacity, lifting chromatic album-art bands into airy midtones while leaving monochrome covers on the default botanical palette) provide calm luminous depth for floating Liquid Glass to refract, disabling completely under `prefers-reduced-transparency: reduce`.

## Typography

**UI & Body Font:** `-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif` (native platform SF Pro / PingFang SC on macOS, Segoe UI / Microsoft YaHei on Windows; Tauri's strict offline CSP disallows external web fonts).
**Numeric Variant:** `tabular-nums` enforced globally at `:root`.

**Character:** Quiet, high-legibility desktop utility typography tuned for dense bilingual Simplified Chinese (`zh-CN`) and Latin libraries, separating table chrome, active playback, and Immersive Mode focal titles through calibrated weight (`400`–`650`) and tight sizing steps (`11px`–`22px`) without display ornamentation.

### Hierarchy
- **Headline** (`650`, `22px`, `1.5` line-height, `0.01em` tracking): Empty-state and scanning-state focal heading at standard viewport height, and the upper fluid ceiling of Immersive Mode's track title (`clamp(18px, 2.6vh, 22px)`).
- **Headline Compact** (`650`, `19px`, `1.5` line-height, `0.01em` tracking): Compact empty-state focal heading below `540px` viewport height.
- **Immersive Title** (`650`, `18px` floor scaling fluidly via `clamp(18px, 2.6vh, 22px)`, `1.5` line-height): Centered active song heading inside Immersive Mode's bottom-anchored player stack.
- **Lyric Active** (`680`, `clamp(19px, 2.7vh, 24px)`, `1.42` line-height): Synchronized lyric lines in Immersive Mode's left scrolling column; active line holds full `opacity: 1` at `scale(1)` and sweeps left-to-right (including sequentially across multi-line wraps via `display: inline` + `background-clip: text`) through the three-stop botanical-jade gradient (`--lyric-p` updated at `60fps` via `requestAnimationFrame` from `-7%` to `108%`, freezing on pause/scrubbing and simplifying to a static jade gradient under `prefers-reduced-motion: reduce`), while adjacent and distant lines step to `scale(.92)` and `0.52` / `0.30` opacity (`0.56` / `0.34` during instrumental intros).
- **Lyric Plain** (`500`, `clamp(16px, 2.2vh, 19px)`, `1.65` line-height, `0.84` opacity): Unsynced embedded plain-text lyrics in Immersive Mode's left column, starting cleanly near the upper feathered edge (`14cqh 18cqh` block padding).
- **Title** (`600`, `14px`, `1.5` line-height): Active playing track title (in `#166f53` light / `#5ec9a4` dark) and Now Playing song title in the player dock.
- **Body** (`400`–`500`, `14px`, `1.5` line-height): Resting track titles (`500` weight in primary ink), empty-state helper copy (`400` in muted ink), and Immersive Mode artist/album subtitle (`400` in muted ink).
- **UI Compact** (`400`–`600`, `13px`, `1.5` line-height): Floating header toolbar (`600` on primary directory CTA, `500` on track count), artist/album/duration table cells, and floating alert messages (`17px` line-height below `540px` height in Immersive Mode).
- **Label** (`400`–`600`, `12px`, `1.5` line-height): Sticky table column headers (`600`), track index numerals, live scanning status pill, dock Now Playing artist/album subtitle, and Immersive Mode timeline timestamps.
- **Caption** (`400`, `11px`, `1.5` line-height): Elapsed and total duration counters flanking the player dock's timeline scrubber.

### Named Rules
**The Tabular Numerals Everywhere Rule.** Document-level `tabular-nums` locks digit widths across track indices (`#`), song durations, scanning counters, and ticking playback timestamps so numbers never shift horizontally during playback or scanning.

**The Single-Line Ellipsis Rule.** Directory paths, table cells, dock Now Playing metadata, and Immersive Mode titles always remain single-line with `text-overflow: ellipsis` and `min-width: 0` guards; only floating error alerts may wrap across lines (`overflow-wrap: anywhere`, vertically scrollable up to `25vh`, capped at `3em` or `34px` below `540px` height while Immersive Mode is open).

## Layout

MusicPlayer occupies a full-viewport isolated desktop shell (`100vh`, `overflow: hidden`) calibrated for `960x640` default windows down to `720x460` minimum bounds. Layers stack across six explicit depth planes:

1. **Sculpted Ambient Backdrop Plane (base, non-interactive):** Three ringed radial ellipses painting silky botanical or album-sampled ambient ribbons at `17%` light / `25%` dark opacity.
2. **Track Canvas Plane (`z-index: 1`):** Full-bleed vertical scroll container running edge-to-edge under both floating capsules with `110px` top and `112px` bottom padding, matching `scroll-padding`, and a subtle under-glass scroll mask (`rgb(0 0 0 / .055)` beyond `106px` top / `100px` bottom) so scrolled rows remain a soft optical whisper behind sheer glass without reducing chrome legibility.
3. **Reactive Scroll-Edge Scrims (`z-index: 6`, non-interactive) & Sibling Column-Header Overlay (`z-index: 10`):** Top (`70px`) and bottom (`122px`) linear fades from the canvas base stay quiet at rest (`0.08` opacity) and rise gently (`0.32`, `220ms`) when scrolled; a sibling column-header overlay sits flush below the header (`top: 66px`, `44px` tall with `8px` top inset, compensated for scrollbar gutter width) so its backdrop blur refracts scrolling rows cleanly.
4. **Floating Clear Liquid Glass Chrome (`z-index: 20`):** Detached header (`12px` from top, `54px` tall) and player dock (`14px` from bottom, `86px` tall, `overflow: visible` so external dock cover hover frames never clip), aligned horizontally to the shared fluid gutter (`clamp(14px, 2.25vw, 32px)`).
5. **Immersive Mode Overlay (`z-index: 40`, portaled to `document.body`):** Full-viewport chrome-free modal dialog (`role="dialog"`, `aria-modal="true"`) fading in over a receding main shell (`scale(.975)`, `opacity: .25`, `inert`) over `380ms ease-in-out` (`160ms` opacity-only under `prefers-reduced-motion: reduce`), and exiting via a direct `380ms ease-out` fade (`160ms ease-out` under reduced motion) while the library shell eases smoothly back in. Its two-row vertical CSS Grid (`grid-template-rows: minmax(0, 1fr) auto`, `padding: clamp(24px, 4vh, 42px) var(--pad) clamp(20px, 3.6vh, 34px)`, `gap: clamp(16px, 3vh, 26px)`) separates visibility (`data-state="open | closed"`) from stage layout (`data-layout="centered | expanded"`):
   - **No Lyrics (Solo Stage):** Stays permanently in `centered` with the enlarged square hero cover (`--hero-size: clamp(220px, min(57vh, 100vh - 216px, 78vw), 460px)`) centered above the cover-width-matched bottom player stack (`width: var(--hero-size)`), executing zero horizontal slide or lyrics unfold.
   - **With Embedded Lyrics (Staged Enter, Direct Ease-Out Exit):** Uses a container-queried horizontal grid (`container-type: inline-size`, `grid-template-columns: minmax(0, 1fr) var(--slot-size)`, `width: min(960px, 100%)`, `gap: clamp(24px, 4.5vw, 58px)`, `--slot-size: clamp(200px, min(50vh, 100vh - 236px, 38vw), 380px)`). On enter, `.hero-slot` arrives dead-center via pure CSS `--cover-shift: calc((var(--slot-size) - 100cqi) / 2)` while `.lyrics-panel` stays hidden (`opacity: 0; translateX(-20px) scale(.985)`) and `.immersive-content` lifts in via `@keyframes immersive-enter`; after `320ms`, `data-layout="expanded"` shifts `--cover-shift` to `0px` (`420ms ease-in-out`), expands `.immersive-player` to `--expanded-width: clamp(340px, 56vw, 540px)`, and unfolds the unboxed scrolling lyrics (`height: min(100%, calc(var(--slot-size) + 40px))`, `14%`/`84%` vertical fade mask) over `360ms ease-in-out` after a `60ms` stagger. On exit, `stage` moves directly to `closed` while `data-layout` stays frozen (and any in-flight transitions plus the active lyric `--lyric-p` sweep are pinned), letting the entire Immersive sheet fade directly over `380ms ease-out` with `0px` cover or lyrics shift; reopening resets cleanly to `centered` before double-`rAF` re-enables layout transitions (`data-resizable="true"`). Mid-session track switches between lyric and solo tracks continue to transition smoothly (`340ms ease-in-out` cover recenter/resize, `240ms` lyrics fold). Under `prefers-reduced-motion: reduce`, lyric tracks open and close in the expanded layout with `160ms` opacity-only fades (`ease-in-out` enter / `ease-out` exit) and zero horizontal translation.
6. **Floating Glass Error Alert (`z-index: 50`, `position: fixed`):** Centered `108px` above the bottom edge during library browsing and repositioned to `top: 18px` (`bottom: auto`) whenever Immersive Mode is open. While an Immersive alert is active, the stage automatically reserves extra top clearance (`padding-block: 86px 16px`, `gap: 16px`, `--hero-size: min(57vh, 100vh - 272px, 78vw, 460px)` solo or `min(46vh, 100vh - 278px, 36vw, 350px)` with lyrics) so even hovering the hero cover with its external `8px` Liquid Glass border clears the alert cleanly.

The virtualized track table uses a 5-column CSS Grid (`42px minmax(0, 1.55fr) minmax(0, 0.9fr) minmax(0, 1.05fr) 64px`) with `clamp(12px, 2vw, 28px)` column gap, `0 18px 0 8px` internal row padding, and fixed `46px` rows windowed with a 6-row overscan buffer decoupled from playback position ticks. The player dock uses a 3-zone grid (`minmax(0, 1fr) minmax(300px, 46%) minmax(0, 1fr)`, `14px` gap) with `14px` Now Playing spacing so the `5px` external dock cover hover border breathes cleanly beside the song title.

- **Compact Width (`max-width: 790px`):** Tightens header gap (`7px`), directory CTA padding (`0 12px`), unified search capsule basis (`184px` with `10px` left padding, keeping the placeholder unclipped alongside live scanning and `N / M 首` counts), table row padding (`0 12px 0 4px`) and column gap (`12px`), dock grid (`minmax(0, 1.28fr) 292px minmax(112px, 0.72fr)`, `8px` gap), Now Playing gap (`10px`), dock cover (`44px`, `--frame-outset: 4px`), transport gap (`10px`), and volume slider width (`74px` max).
- **Compact Height (`max-height: 540px`):** Compacts the empty-state record emblem (`68px`, `10px` bottom margin), empty-state heading (`19px`), empty-state CTA (`36px` tall, `12px` top margin), Immersive hero cover (`clamp(180px, min(55vh, 100vh - 196px, 72vw), 260px)` solo / `clamp(164px, min(46vh, 100vh - 208px, 34vw), 232px)` with lyrics, `--frame-outset: 6px`), two-column lyrics gap (`clamp(18px, 3.5vw, 32px)`) and panel height (`min(100%, calc(var(--slot-size) + 18px))`), Immersive stage padding (`18px 14px` block) and gap (`14px`), Immersive player gap (`8px`, `min(460px, 100%)` width with lyrics), Immersive circular controls (`40px` prev/next, `48px` play), and Immersive alert metrics (`2px` block padding, `17px` line-height, `34px` max message height, with alert-active stage clearance at `padding-block: 75px 8px`, `gap: 14px`, `--hero-size: min(55vh, 100vh - 230px, 72vw, 244px)` solo or `min(44vh, 100vh - 236px, 33vw, 206px)` with lyrics, and player stack `gap: 5px; line-height: 1.25`).

## Elevation & Depth

Depth uses an optically authentic Clear Liquid Glass hierarchy modeled on Apple iOS 27 and macOS Tahoe 26. Resting track rows carry zero shadows and zero blur; elevated surfaces—detached chrome capsules, the single active playing track pill, Immersive circular controls, and external cover hover frames—never use flat uniform `1px` opaque borders. Instead, each combines a sheer top-to-bottom lens gradient, live backdrop refraction, a masked `135deg` corner-weighted directional specular border (`-webkit-mask-composite: xor; mask-composite: exclude`), and soft inner glass-wall caustic glow.

- **Clear Liquid Glass Capsule Optics (Sole Material):** Light surfaces use `blur(22px) saturate(210%) brightness(1.04)` over a sheer lens fill (`54%` top -> `18%` -> `11%` clear center -> `38%` bottom bounce) with a `1.25px` masked corner-weighted specular rim (`98%` / `92%` corners tapering to `9%` pine along straight spans). Dark surfaces use `blur(24px) saturate(210%) brightness(1.08)` over an ultra-sheer lens fill (`11%` white top -> `3.5%` mint -> `6%` deep dark -> `8.5%` mint bounce) with a `1.25px` masked corner-weighted rim (`62%` / `46%` corners tapering to `4.5%` along straight spans).
- **Active Playing Track Pill Optics:** Applies `blur(18px) saturate(195%)` over a sheer luminous jade lens gradient (`62%` white -> `9%` jade -> `28%` light; `13%` mint -> `10%` jade -> `7%` dark) and a `1.25px` masked jade-tinted corner-weighted specular rim, lifting only the active track cleanly above the flat playlist.
- **External-Only Liquid Glass Artwork Hover Frame (Dock & Hero):** Interactive covers wrap their artwork inside `.cover-media` (`z-index: 1`, `opacity: 1` always, zero overlay or sheen on top of the image). Strictly **outside** the cover (`inset: calc(-1 * var(--frame-outset))` — `5px` dock / `8px` hero), `::before` (`z-index: 0`) renders the translucent Liquid Glass border ring with live `backdrop-filter: blur(18px) saturate(210%) brightness(1.08)`, sheer glass fill, and caustic bevel shadow, while `::after` (`z-index: 2`, `padding: 1.5px`, `mask-composite: exclude`) traces the razor-crisp corner-weighted specular rim along the outer perimeter of the glass frame—touching zero interior artwork pixels.
- **Scrolled Column-Header Overlay Backdrop:** Transparent at rest; once scrolled, applies `blur(22px) saturate(165%)` over canvas tint (`72%` light / `78%` dark) with a `1px` bottom hairline.
- **Immersive Cover Wash Backdrop:** Full-bleed embedded artwork softened with `filter: blur(65px) saturate(145%)` at `10%` light / `14%` dark opacity behind the centered Immersive stage (falling back to the 3-ribbon botanical ambient wash when no cover is embedded).
- **Reduced Transparency (`prefers-reduced-transparency: reduce`):** Strips every `backdrop-filter`, hides `.ambient`, `.immersive-wash`, and all `::before`/`::after` masked specular rims, flattens primary Botanical Jade buttons (`.choose`, `.play`, `aside .retry`) to solid color with zero drop shadow, renders the recessed header search capsule, circular utility wells (`.refresh`, `.theme`), and secondary alert actions (`aside button:not(.retry)`) in solid `--bg` with `1px solid var(--rail)` and zero shadow, and renders chrome capsules, alerts, Immersive circular controls, scrolled column headers, and external hover frames in solid `--solid` (`#fafcfb` / `#172225`) with crisp `1px solid var(--rail)` borders (while active track pills, idle dock wells `.art:not(.art-trigger)`, and `.buffering` / `.buffering button` render in solid `--row-solid` `#e5f4ee` / `#16352f`).

### Shadow Vocabulary
- **Floating Glass Capsule (Light)** (`box-shadow: inset 0 1.5px 2px rgb(255 255 255 / .92), inset 0 -2px 5px rgb(164 224 206 / .22), inset 0 0 14px rgb(255 255 255 / .34), 0 0 0 .5px rgb(18 52 42 / .09), 0 16px 38px -14px rgb(16 48 38 / .12), 0 4px 12px -4px rgb(16 48 38 / .06)`): Soft inner caustic wall glow, whisper-fine outer physical boundary, and wide airy lift for the light header and dock.
- **Floating Glass Capsule (Dark)** (`box-shadow: inset 0 1.5px 2px rgb(255 255 255 / .24), inset 0 -1.5px 5px rgb(132 232 198 / .14), inset 0 0 18px rgb(208 248 234 / .055), 0 0 0 .5px rgb(255 255 255 / .06), 0 18px 44px -12px rgb(0 0 0 / .64), 0 4px 12px -3px rgb(0 0 0 / .42)`): Subtle mint-white glass-wall caustic glow and deep obsidian grounding lift.
- **Active Track Liquid Glass Pill (Light / Dark)** (`box-shadow: inset 0 1px 2px rgb(255 255 255 / .86), inset 0 -2px 6px rgb(75 185 145 / .13), 0 5px 16px -8px rgb(16 74 56 / .18)` light; `inset 0 1px 2px rgb(215 255 238 / .22), inset 0 -2px 6px rgb(72 219 173 / .10), 0 6px 18px -7px rgb(0 0 0 / .40)` dark): Top specular catch, soft lower jade caustic bounce, and gentle lift paired with the `1.25px` masked jade directional rim.
- **External Cover Hover Glass Ring (Light / Dark)** (`box-shadow: inset 0 2px 3px var(--glint), inset 0 -2px 4px rgb(118 216 185 / .38), 0 0 0 .5px rgb(18 52 42 / .14), 0 6px 16px -5px var(--shadow)` light; `inset 0 1.5px 3px rgb(255 255 255 / .32), inset 0 -2px 4px rgb(120 240 200 / .20), 0 0 0 .5px rgb(255 255 255 / .08), 0 8px 20px -6px var(--shadow)` dark): Liquid Glass caustic wall depth strictly inside the external `5px` / `8px` border ring.
- **Dock & Hero Cover Elevation (`.cover-media`)**: Dock rests at `0 2px 8px -2px var(--shade)` and lifts to `0 10px 22px -6px var(--art-shadow)` on hover; Immersive hero rests at `0 22px 48px -16px var(--art-shadow), 0 4px 14px -4px var(--shadow)`, deepens to `0 26px 54px -16px var(--art-shadow), 0 6px 18px -4px var(--shadow)` on hover while playing, and balances at `0 20px 42px -14px var(--art-shadow), 0 4px 14px -4px var(--shadow)` when hovering while paused.
- **Primary Accent Pill** (`box-shadow: inset 0 1px 1px rgb(255 255 255 / .42), inset 0 -1px 1px var(--shade), 0 3px 9px -3px var(--accent-shadow)`): Specular top rim and jade-tinted drop shadow expanding to `0 4px 13px -2px` on hover.
- **Immersive Circular Glass Control** (`box-shadow: inset 0 1px 2px var(--glint), inset 0 -2px 5px var(--jade-wash), 0 6px 16px -5px var(--shadow), 0 2px 4px -2px var(--shade)`): Floating glass orb depth paired with its `1.25px` masked directional rim.
- **Circular Control Well** (`box-shadow: inset 0 1px .5px var(--glint), inset 0 -1px 2px var(--control), 0 1px 2px var(--shade)`): Recessed glassy utility well for refresh, theme, and alert dismiss buttons.
- **Recessed Header Search Well** (`box-shadow: inset 0 1px 2px var(--shade), inset 0 -1px .5px var(--sheen), 0 0 0 .5px var(--control)`, stepping bottom rim to `var(--edge)` on `:focus-within`): Concave translucent well recessed inside the floating Clear Liquid Glass header, transitioning `background-color` smoothly across `--control` (resting), `--hover` (pointer hover), and `--sheen` (focused) under a constant subtle vertical wash while keeping its perimeter neutral so keyboard focus speaks through a single `2px` jade outer ring.
- **Empty-State Record Disc & Idle Dock Well** (`box-shadow: inset 0 1px 1px var(--glint), inset 0 -3px 5px var(--sheen), 0 10px 24px -9px var(--shadow), 0 2px 5px -1px var(--shade)` on `.record`; `inset 0 1px 1px var(--glint), inset 0 -2px 4px var(--sheen), 0 2px 6px -2px var(--shade)` on `.art:not(.art-trigger)`): Sculpted concentric glass disc anchoring empty/scanning states and matching botanical-jade glass well for the idle dock note (attenuating `--glint` to `var(--edge)` in dark / system-dark mode to keep icon contrast `>= 4.5:1`).
- **Range Slider Thumb** (`box-shadow: 0 1px 4px var(--shade)`): Subtle lift beneath the `13px` circular scrubber thumb.

### Named Rules
**The Corner-Weighted Specular Rim Rule.** Every Liquid Glass surface—header, dock, alert, active playing row, Immersive glass controls, and external cover hover frames—replaces uniform opaque perimeter borders with a `135deg` `mask-composite: exclude` specular gradient ring (`1.25px` on chrome, `1.5px` on cover frames) that catches bright light along top-left and bottom-right curves and fades whisper-thin along straight edges.

**The Clear-Only Optical Hierarchy Rule.** MusicPlayer renders exclusively in sheer Clear Liquid Glass (no Tinted mode toggle and no murky dark-slate fills): resting track rows stay completely flat on the crisp porcelain or obsidian canvas, while detached chrome capsules and the active track pill refract flowing ambient depth—collapsing cleanly to solid fills with `1px solid var(--rail)` borders under `prefers-reduced-transparency: reduce`.

## Shapes

The geometry maintains strict concentric iOS 27 / macOS Tahoe 26 capsule-and-squircle alignment so controls, covers, and external glass frames echo their parent curvature:

- **Full Capsules (`999px`):** Detached `54px` header bar, all circular and pill buttons (`34px`–`54px`), live scanning status pill, slider tracks, equalizer bars, and thin scrollbar thumb.
- **Generous Squircles (`26px` and `24px`):** Detached `86px` player dock (`26px`), Immersive Mode square hero cover artwork (`26px`), and multi-line-capable floating error alerts (`24px`).
- **Active, Resting Row, Lyric Hover & Match Corners (`14px`, `12px`, `10px`, and `4px`):** The elevated Liquid Glass active track pill uses `14px` radius, flat resting and hovered track rows use `12px` radius, interactive synchronized lyric hover pills hug their text with `10px` radius, and inline search match highlights (`<mark class="match">`) use tight `4px` corners with `0 1px` padding.
- **Concentric External Cover Glass Frames (`18px` / `34px` outer over `13px` / `26px` inner):** External Liquid Glass hover borders compute exact concentric radii via `calc(var(--art-radius) + var(--frame-outset))`—`13px + 5px = 18px` (`17px` compact) around the dock cover and `26px + 8px = 34px` (`32px` compact) around the Immersive hero cover—while keyboard focus clears the outer rim at `calc(var(--frame-outset) + 3px)` (`8px` dock / `11px` hero).
- **True Circles (`50%`):** `13px` playback/volume slider thumbs and the `92px` empty-state record emblem with concentric inner grooves inset at `6px` and `12px`.
- **Custom Inline SVG Iconography, Default Cover & App Icon:** Every UI glyph is drawn on a `24x24` viewBox inheriting `1.8px` rounded strokes and joins (including the continuous symmetrical acoustic `wave` emblem in the empty-library `.record` disc; only `4px` on pause bars and solid fills on playback triangles and `themeAuto` half-disc differ), spanning `13px` (row hover play) to `38px` (empty-state record wave) across 22 utility, search, transport, playback-mode, recovery, diagnostics, theme, and alert glyphs. Tracks without embedded album art display `src/assets/default-cover.svg` (a resolution-independent `400x400` teal-jade diagonal gradient `#36a2a5` -> `#54c89a` -> `#80eb99` layered with two translucent near-tangent circles). The bundled application icon (`src-tauri/icons/icon.svg`, Botanical Jade radial disc with concentric white vinyl grooves and directional sheen) ships as an `80.47%` Apple continuous squircle with soft native drop shadow in `icon.icns` (`16`–`1024px`) and a `93.75%` shadowless continuous squircle in `icon.ico` (`16`/`24`/`32`/`48`/`64`/`256px`) and desktop/favicon PNGs (`32`–`512px`).

### Named Rules
**The Concentric Nesting Rule.** Nested elements and external hover frames compute mathematically concentric corner radii: `13px` dock artwork sits concentric inside the `26px` dock, its external `5px` Liquid Glass border expands to `18px`, the `26px` Immersive hero cover expands to `34px` at `8px` outset, and focus outlines clear the frame by an extra `3px`.

**The Liquid Glass Active Pill Rule.** Active playback in the track list is signaled by a full-width `14px`-rounded sheer jade Liquid Glass pill with a masked `1.25px` directional specular rim and soft caustic glow—never by a vertical accent stripe along the left edge or a flat uniform gray border.

**The Pristine Uncovered Artwork Rule.** Interactive album covers in both the player dock and Immersive Mode never stamp icons, dim opacity, or draw gradient sheen/overlays on top of the cover image (`opacity: 1` inside `.cover-media` at `z-index: 1`); affordance is communicated exclusively through gentle scaling and a genuine external Liquid Glass border frame projecting outside the cover edge.

## Components

Controls feel tactile, spring-damped (`180ms cubic-bezier(.22, 1, .36, 1)` with `scale(.94)` press compression on standard buttons), and optically integrated into sheer Clear Liquid Glass. Every interactive element exposes a `2px` botanical-jade `:focus-visible` outline (`2px` offset on standard buttons and sliders, `-2px` inset on track rows, `calc(var(--frame-outset) + 3px)` on interactive cover triggers to clear the external Liquid Glass frame) and drops to `0.45` opacity when disabled. Under `prefers-reduced-motion: reduce`, active standard button presses swap scale for a soft inset shadow, artwork triggers disable scaling while keeping `160ms ease-in-out` opacity fades on the external glass border, animations pause gracefully, and Immersive transitions shorten to `160ms` opacity-only fades.

### Buttons
- **Shape:** Full pill or true circle (`999px` radius), `34px` minimum touch target (`42px` dock play; `44px` / `40px` compact Immersive previous/next; `54px` / `48px` compact Immersive play).
- **Primary Pill CTA (`选择目录`):** Botanical jade fill (`#1a7d5e` light / `#1c8162` dark) with a `4%` resting dark glaze that clears to `#1d8464` / `#1d8565` on hover, pure white `#ffffff` label (`13px`, `600` weight), `0 15px` padding (`0 21px` and `38px` tall in the empty state), `7px` icon gap, and specular jade lift.
- **Primary Circular Play Button:** `42px x 42px` in the dock (`20px` play/pause icon) and `54px x 54px` (`48px` compact) in Immersive Mode (`25px` icon), sharing the botanical jade fill and specular hover lift.
- **Circular Control Well (Refresh, Theme, Alert Dismiss):** `34px x 34px` circle filled with a subtle `155deg` translucent well gradient (`--control` to `--hover`), crisp top specular glint, and subtle inner depth; refresh rotates (`1s linear infinite`) while scanning.
- **Ghost Transport & Utility (Dock Previous, Next, Mode, Mute):** `34px x 34px` transparent circle shifting to hover wash (`rgb(18 63 49 / 0.065)` light / `rgb(208 248 231 / 0.075)` dark); the playback mode button sits in muted ink for sequential mode and switches to botanical jade text (`#166f53` / `#5ec9a4`) for loop and shuffle modes.
- **Immersive Circular Liquid Glass Controls (Previous, Next):** `44px` (`40px` below `540px` viewport height) circular orbs (`21px` icons) using sheer `--glass-fill`, `backdrop-filter: var(--optics)`, soft caustic shadow, and a `1.25px` masked corner-weighted specular rim, shifting gently on hover.

### Chips & Status Indicators
- **Scanning Status Pill:** Compact `999px` pill (`4px 10px` padding, `12px` tabular text) in translucent jade wash (`rgb(26 142 104 / 0.11)` light / `rgb(34 118 90 / 0.24)` dark) with botanical jade text (`#166f53` / `#5ec9a4`) displaying progressive metadata scan counts.
- **Delayed Buffering Pill (`.buffering`):** Appears after a `300ms` grace period while waiting (`opening` / `seeking` / `buffering`) in place of the reserved dock or Immersive artist/album subtitle (`visibility: hidden`, zero vertical layout jump). Sized to `21px` height (`bottom: -1px`, `gap: 6px`, `0 0 0 8px` padding) to sit flush within the `44px` compact cover height, using translucent `var(--jade-wash)` with a nested `取消` button (`var(--jade-wash)`, hovering to `var(--selection)`) and solid `--row-solid` + `1px solid var(--rail)` under `prefers-reduced-transparency: reduce`.

### Inputs / Fields
- **Unified Header Search Capsule (`.search`):** Recessed `34px`-tall `999px` pill (`flex: 0 0 clamp(188px, 24.5vw, 256px)`, `184px` below `790px` width, `0 6px 0 11px` padding, `6px` gap) nested directly inside the floating Clear Liquid Glass header without extra toolbar rows or scope dropdowns. Pairs a `15px` inline search icon (shifting to `--accent-text` on `:focus-within`), native `<input type="search">` with stripped WebKit clear chrome, `caret-color: var(--accent-text)`, `.82`-opacity `--clear-sub` placeholder (`搜索歌曲、歌手或专辑`), and a `24px` circular clear button rendered only when a query exists and tracks are loaded. Smoothly transitions `background-color` across `--control` -> `--hover` -> `--sheen` over a constant subtle vertical wash, exposes a single `2px` jade outer focus ring via `.search:has(input:focus-visible)`, and drops to `0.45` opacity when no directory tracks are loaded. Supports `Cmd/Ctrl + F` focus/select, two-step `Escape` (clear text first, blur on second press), and `ArrowDown` to focus the first visible match.
- **Playback Timeline & Volume Sliders:** Native `<input type="range">` styled with a `26px` pointer hit zone and a `5px` pill rail dynamically filled from `--progress-color` (`#1a7d5e` light dock, `#166f53` light Immersive, `#5ec9a4` dark dock and Immersive) to `--rail`, paired with a `13px` circular thumb (`#ffffff` light / `#0d1214` dark interior, `2px` `--progress-color` border, subtle shadow). The thumb scales to `1.2x` (`160ms`) on hover, focus, or active drag and hides cleanly when disabled. Volume sliders cap at `96px` (`74px` below `790px` width).

### Navigation (Floating Clear Glass Header)
- **Layout & Surface:** Detached `54px` sheer Clear Liquid Glass pill (`999px` radius, `0 9px` padding, `10px` gap, `border: 0`, `1.25px` masked corner-weighted specular rim) pinned `12px` from the top edge inside the shared fluid gutter.
- **Content & States:** Houses controls in stable horizontal order: primary directory picker, circular refresh button, selectable truncating directory path, conditional scanning pill, tabular track count (`N 首` at rest, `M / N 首` while filtering so count width changes never shift the search capsule), recessed unified search capsule (`role="search"`), and System/Light/Dark appearance cycle button, paired with a polite `.sr-only` match-count live region. No Clear/Tinted toggle appears; secondary text automatically boosts to `#35413d` (light) / `#d2e0da` (dark).

### Floating Clear Glass Player Dock & External-Border Cover Trigger
- **Layout & Surface:** Detached `86px` rounded-squircle sheer Clear Liquid Glass capsule (`26px` radius, `0 12px` padding, `14px` gap, `overflow: visible`, `1.25px` masked directional rim) pinned `14px` from the bottom edge inside the shared fluid gutter.
- **Interactive Cover-Art Trigger (Non-Covering External Liquid Glass Frame):** When idle (no track selected), renders a static `52px` (`44px` compact) `13px`-rounded Botanical Jade glass well (`.art:not(.art-trigger)`, sharing `.record`'s `1px solid var(--edge)` border, radial `--jade-wash`, and `--accent-text` `24px` music note, with dark-mode `--glint: var(--edge)` contrast refinement and solid `--row-solid` reduced-transparency fallback). Once a track is selected, upgrades to `<button type="button" class="art art-trigger">` (`aria-label="进入沉浸模式"`, `aria-expanded`) wrapping the artwork inside `.cover-media` (`z-index: 1`, crisp `opacity: 1` `<img>` rendering embedded artwork or `src/assets/default-cover.svg` teal dual-circle gradient fallback). On hover or `:focus-visible` (`240ms var(--ease)`), the button gently lifts (`scale(1.05)`, active press `1.005`), `.cover-media` deepens its drop shadow while keeping the cover image **100% uncovered and full-opacity**, and strictly outside the cover (`5px` outset, `4px` compact, `18px` concentric radius), `::before` (`z-index: 0`, real `backdrop-filter: blur(18px) saturate(210%) brightness(1.08)` glass ring) and `::after` (`z-index: 2`, `1.5px` masked corner-weighted outer specular rim) bloom from `opacity: 0; scale(.96)` to `opacity: 1; scale(1)`.
- **Now Playing, Transport & Volume Zones:** `14px` (`10px` compact) Now Playing gap keeps the external hover border clear of the single-line `600`-weight title and `12px` artist/album subtitle; the centered 5-column transport cluster (`mode`, `prev`, `play`, `next`) stacks `2px` above the `11px` timestamped timeline, balanced by mute and volume controls on the right.

### Track Table & Active Liquid Glass Track Pill
- **Structure & Frosted Column Header:** Semantic ARIA table with a sibling overlay column-header row (`top: 66px`, `44px` tall, `12px` `600` weight, gutter-aligned to the scroll container) that gains a `blur(22px) saturate(165%)` canvas scrim (`72%` light / `78%` dark) and `1px` bottom hairline once scrolled.
- **Resting & Hover Rows:** `46px` rows (`12px` radius, `outline-offset: -2px`) stay flat on the porcelain or obsidian canvas at rest; hover applies `hover-wash` and swaps the index numeral for a `13px` play icon. Unplayable tracks show the warning icon in alert vermilion/coral and dim the title to muted ink.
- **Active Playing Liquid Glass Row:** Elevates into a `14px`-rounded sheer jade Liquid Glass pill (`backdrop-filter: blur(18px) saturate(195%)`, sheer jade lens gradient, `1.25px` masked jade directional specular rim, soft caustic glow), displaying `#166f53` / `#5ec9a4` accent text, `600`-weight title, and a 3-bar animated equalizer (`3px` rounded bars; static `60%`/`100%`/`75%` bars under reduced motion) or `16px` pause icon when paused.
- **Search Match Highlights & No-Match Empty State:** Real-time multi-term filtering across song title, artist, and album wraps matched substrings in `<mark class="match">` (`4px` radius, `0 1px` padding, `600` weight; resting `--accent-text` on `--jade-wash`, active playing row `--match-active` on `--selection`, unplayable failed row `--sub` on `--hover`; missing-tag `—` dashes are never highlighted). Selecting any filtered row plays immediately while preserving the full-directory Rust playback queue; clearing search recenters the active track in the virtualized viewport. When no tracks match, the canvas displays the sculpted record disc, `没有找到匹配曲目`, `当前目录中没有匹配“<span class="empty-term">…</span>”的歌曲、歌手或专辑` (capping `.empty-term` to `min(22ch, 46vw)` single-line ellipsis so quotes and suffix stay intact), and a primary `清除搜索` CTA.

### Pure Chrome-Free Immersive Mode Dialog
- **Staged Entrance, Direct Ease-Out Exit & Focus Choreography:** Portaled `role="dialog"` (`aria-modal="true"`) governed by a three-stage state machine (`closed -> centered -> expanded` on enter, direct `expanded / centered -> closed` on exit) with frozen `data-layout` during exit. On enter, Stage 1 fades the overlay in (`380ms ease-in-out` with `@keyframes immersive-enter`) over the receding main shell (`scale(.975)`, `opacity: .25`, `inert`) with the hero cover dead-center; if embedded lyrics exist, Stage 2 (`320ms` after open) glides `.hero-slot` rightward (`420ms ease-in-out`), widens `.immersive-player`, and unfolds `.lyrics-panel` (`360ms ease-in-out 60ms`), while solo tracks remain `centered` with zero extra motion. On exit, the dialog immediately transitions to `data-state="closed"` while keeping `data-layout` and any in-flight transitions (plus the active lyric `--lyric-p` sweep) pinned in place, fading the entire Immersive sheet smoothly over `380ms ease-out` without recentering the cover; reopening snaps cleanly back to `centered` before double-`rAF` sets `data-resizable="true"`. Switching tracks mid-session continues to handle `expanded <-> centered` smoothly (`340ms ease-in-out` cover recenter/resize with a `60ms` lyrics-load grace window and outgoing lyrics retention). Traps `Tab` focus in left-to-right visual order across `.lyrics-panel` (only when `expanded`, `inert` and `tabIndex={-1}` otherwise, keeping click-to-seek lines at `tabIndex={-1}`), the hero cover button, timeline slider, transport buttons, and any active alert dismiss button; exits cleanly via cover click, `Enter`/`Space` on cover, or `Escape`, restoring focus to the dock cover trigger.
- **Adaptive Two-Row Stage Layout:** Full-viewport two-row CSS Grid (`grid-template-rows: minmax(0, 1fr) auto`, `gap: clamp(16px, 3vh, 26px)`) with zero corner exit chrome:
  1. **Interactive Hero Cover Artwork (Solo Center or Gliding Right Slot):** Semantic `<button type="button" class="hero-art">` (`aria-label="退出沉浸模式"`, `data-playing`) sized to `--hero-size` (`--slot-size` when lyrics exist; `26px` squircle corners, rendering embedded artwork or `src/assets/default-cover.svg` teal dual-circle gradient fallback inside `.cover-media`). Uses composable `scale(calc(var(--play-scale) * var(--hover-scale)))` over `360ms ease-in-out` (`1` playing / `0.93` paused) with the non-covering external Liquid Glass hover/focus frame (`--hover-scale: 1.03`, `8px` outset / `6px` compact, `opacity: 1` pristine artwork, live `backdrop-filter` ring + `1.5px` masked corner-weighted rim).
  2. **Dynamic Synchronized Lyrics Column with Botanical-Jade Sweep (Left Column, Conditional):** Rendered strictly when the track carries embedded lyrics (extracted on-demand via `get_track_lyrics` with a 24-entry LRU cache and empty LRC phrase-end `end_ms` timestamps). Unboxed floating left-aligned typography inside `.lyrics-panel` (`role="region"`, `aria-label="歌词"`, `container-type: size`, hidden scrollbar, vertical `14%`/`84%` fade mask). Synchronized LRC lines center smoothly (`40cqh`/`46cqh` padding, `42%` focal band) as playback advances, emphasize the active line (`opacity: 1`, `scale(1)`, `680` weight) with a `60fps` `requestAnimationFrame` botanical-jade gradient sweep (`--lyric-p` `-7%` -> `108%` via inline `background-clip: text` across `#0f5c44 -> #166f53 -> #239671` light / `#35a882 -> #5ec9a4 -> #9df0d2` dark into `62%` light / `60%` dark unsung ink, freezing cleanly on pause, scrubbing, or direct exit fade, and collapsing to a static jade gradient under `prefers-reduced-motion: reduce`), attenuate neighbors (`0.52` / `0.30`, `scale(.92)`), pause auto-follow for `3.5s` during manual scrolling, and support click-to-seek (`10px` hug-text hover wash returning focus to the dialog). Unsynced plain embedded lyrics render at calm `0.84` opacity with top-aligned `14cqh 18cqh` padding.
  3. **Bottom-Anchored Player Stack (Lower Stage):** Anchored to the bottom row (`width: var(--hero-size)` solo, smoothly widening to `--expanded-width: clamp(340px, 56vw, 540px)` in `expanded`, staying stationary throughout direct `ease-out` exit, and narrowing smoothly on mid-session lyric-to-solo track changes), keeping centered single-line song title, `14px` artist/album subtitle, timeline scrubber, and 3-button transport row unchanged across all states.

### Floating Clear Glass Alert
- **Surface & Behavior:** Fixed sheer Clear Liquid Glass capsule (`z-index: 50`, `24px` radius, `max-width: min(94%, 840px)`, `flex-wrap: wrap`, `5px 6px 5px 15px` padding, `1.25px` masked directional rim, full `var(--glass-shadow)` elevation) pairing a `7.5%`–`8%` warning wash, `var(--glass-fill)`, and `rgb(var(--bg-rgb) / .58)` translucent legibility veil over `var(--optics)` blur, with vermilion/coral alert icon, selectable message text, contextual recovery pills (primary Botanical Jade `重试` / `重试输出` unified with `.choose, .play`, translucent glass `重新选择目录` / `刷新` / `取消`, and sanitized `导出诊断` with width-locked confirmation feedback—scoped strictly inside the alert so normal chrome adds zero icons), and `34px` circular dismiss button (closing hides UI without discarding the in-memory recovery anchor). Floats `108px` above the bottom edge in library mode and repositions to `top: 18px` (`bottom: auto`, with `3em` / `34px` compact max-height and full `Tab` trap reachability across all enabled alert buttons) when Immersive Mode is open while the stage expands its top inset (`86px` standard / `75px` compact).

## Do's and Don'ts

### Do:
- **Do** build every Liquid Glass surface with sheer lens fills, live `backdrop-filter` refraction, `1.25px` `mask-composite: exclude` corner-weighted directional specular rims, and soft inner glass-wall caustics over sculpted silky ambient depth.
- **Do** keep resting track rows flat (`12px` radius, zero shadow or blur) and elevate only the active playing track into a `14px` sheer jade Liquid Glass pill with a masked directional specular rim.
- **Do** reserve botanical jade (`#1a7d5e` / `#1c8162` fills; `#166f53` / `#5ec9a4` text, focus rings, and dark/Immersive progress fills) as the single interactive accent while boosting Clear-glass secondary text (`#35413d` light / `#d2e0da` dark).
- **Do** keep album artwork **100% uncovered and full `opacity: 1`** on hover and focus in both the dock and Immersive Mode, expressing Liquid Glass affordance strictly through the external concentric glass border ring (`5px` dock / `8px` hero outset), gentle composable scaling (`1` / `0.93` hero play/pause breathing), two-stage `ease-in-out` Immersive entrance (centered cover first -> right glide & lyrics unfold for lyric tracks; solo tracks staying centered), and calm direct `380ms ease-out` full-page exit (freezing layout and botanical-jade active-lyric sweep without recentering).
- **Do** anchor Immersive Mode's metadata, timeline scrubber, and `28px`-gapped transport controls near the bottom edge (`--hero-size` solo, `clamp(340px, 56vw, 540px)` in two-column lyrics mode), and float Immersive error alerts at `top: 18px` with top clearance accommodating the hovered hero cover's external glass frame.
- **Do** enforce global `tabular-nums`, single-line ellipsis truncation on metadata, and custom inline `24x24` rounded-stroke SVGs across every view.
- **Do** honor `prefers-reduced-transparency: reduce` (solid `#fafcfb` / `#172225` chrome, alerts, controls, and hover frames with `1px solid var(--rail)`, `#e5f4ee` / `#16352f` active row, idle dock well `.art:not(.art-trigger)`, and `.buffering` pill, zero blur or specular rim masks) and `prefers-reduced-motion: reduce` (static equalizer bars, static botanical-jade active-lyric gradient, opacity-only `160ms` Immersive and external-frame fades, zero scaling or horizontal slide).

### Don't:
- **Don't** use uniform `1px` opaque gray borders or heavy opaque dark-slate fills (`30%+` gray) on Liquid Glass capsules or active rows; authentic Liquid Glass relies on sheer optical transparency and corner-weighted directional specular refraction.
- **Don't** cover, dim, veil, or overlay album artwork with icons, sheen gradients, or inset shadows on hover or focus in either the dock or Immersive Mode, and never reintroduce a top-left corner exit button inside Immersive Mode.
- **Don't** reintroduce a Tinted/frosted glass toggle or opaque toolbar dividers; MusicPlayer is Clear Liquid Glass only, relying on OS reduced-transparency settings for opaque fallbacks.
- **Don't** apply Liquid Glass blur, drop shadows, or heavy borders to inactive resting track rows, and never use a vertical left accent stripe to mark the active track.
- **Don't** clutter Immersive Mode with playlists, sidebars, chrome boxes around lyrics, or secondary utility buttons; keep solo tracks strictly to hero artwork + bottom controls, and keep lyric-bearing tracks strictly to floating unboxed scrolling lyrics on the left, interactive cover on the right, and unchanged bottom controls.
- **Don't** use crimson-rose or overly bright neon greens, external web fonts, remote image URLs, or third-party icon libraries; Tauri's offline CSP (`default-src 'self'; img-src 'self' data:`) mandates native system typography, local embedded artwork, and inline SVGs.
- **Don't** add secondary panels, sidebars, or extra toolbar rows that compromise the single-screen `720x460` minimum desktop window budget.

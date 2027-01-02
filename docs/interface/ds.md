---
name: "Redragon M721-PRO — Hardware Control"
description: "Dark-mode tactical hardware configurator design system for the Redragon M721-PRO gaming mouse, pairing obsidian neutral surfaces with crimson accents and technical typography."
---

## Overview

A precision desktop hardware configurator built for competitive and everyday gamers using the **Redragon M721-PRO**. The interface evokes tactile gaming hardware: matte-black obsidian surfaces, crisp crimson active states, and high-legibility tabular telemetry. It prioritizes immediate scanability, low-latency visual feedback, and zero decorative clutter so players can tune DPI stages, switch profiles, and sync to onboard mouse memory in seconds.

## Colors

The system operates in a dedicated dark theme inspired by matte-black anodized peripherals and Redragon's signature crimson illumination. Deep neutral charcoal layers (`#0D0E11` to `#242830`) eliminate halation and keep the focus on the mouse diagram and DPI controls, while crimson (`#D92038`) marks active tabs, enabled switches, and the primary `Aplicar` action. Semantic status colors are reserved strictly for hardware connection state and DPI stage indicators.

```yaml
colors:
  accent: "#E4293E"
  success: "#22C55E"
  stage-custom: "#E838F5"
  stage-blue: "#3B82F6"
  stage-green: "#22C55E"
  stage-purple: "#A855F7"
  stage-yellow: "#EAB308"
  dark:
    primary: "#FFB3B1"
    on-primary: "#680012"
    primary-container: "#D92038"
    on-primary-container: "#FFFFFF"
    secondary: "#CBD5E1"
    on-secondary: "#0F172A"
    secondary-container: "#242830"
    on-secondary-container: "#E2E8F0"
    background: "#0D0E11"
    on-background: "#F3F4F6"
    surface: "#121418"
    surface-dim: "#0D0E11"
    surface-bright: "#2A2F3A"
    surface-container-lowest: "#0A0B0E"
    surface-container-low: "#16181D"
    surface-container: "#1C1F26"
    surface-container-high: "#242830"
    surface-container-highest: "#2E333D"
    on-surface: "#F3F4F6"
    on-surface-variant: "#9CA3AF"
    outline: "#4B5563"
    outline-variant: "#2A2F3A"
```

## Typography

**Wix Madefor Display** anchors headings, model branding, and navigation tabs with geometric precision. **Instrument Sans** handles UI labels, descriptions, and controls with clean open counters. **Spline Sans Mono** renders all DPI values, button numbers, and hardware profile indices with strict `tabular-nums` alignment.

```yaml
typography:
  headline-lg:
    fontFamily: "Wix Madefor Display"
    fontSize: 28px
    fontWeight: 700
    lineHeight: 34px
    letterSpacing: -0.4px
  headline-md:
    fontFamily: "Wix Madefor Display"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 26px
    letterSpacing: -0.2px
  title-md:
    fontFamily: "Wix Madefor Display"
    fontSize: 15px
    fontWeight: 600
    lineHeight: 20px
    letterSpacing: 0px
  body-md:
    fontFamily: "Instrument Sans"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 20px
    letterSpacing: 0px
  body-sm:
    fontFamily: "Instrument Sans"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 18px
    letterSpacing: 0px
  label-lg:
    fontFamily: "Instrument Sans"
    fontSize: 13px
    fontWeight: 600
    lineHeight: 18px
    letterSpacing: 0.2px
  label-sm:
    fontFamily: "Instrument Sans"
    fontSize: 12px
    fontWeight: 600
    lineHeight: 14px
    letterSpacing: 0.4px
  mono-lg:
    fontFamily: "Spline Sans Mono"
    fontSize: 15px
    fontWeight: 600
    lineHeight: 20px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "Spline Sans Mono"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0.2px
```

## Layout & Spacing

A desktop-first two-column hardware workspace (`max-width: 1200px`) structured around a 4px/8px grid. The top header and navigation bar span full width, the main workspace splits into a 5fr left hardware schematic column and a 7fr right configuration panel, and a docked footer houses the 5 onboard profile slots and hardware sync actions.

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 16px
  gutter-lg: 24px
  gutter-xl: 32px
  section: 24px
  page-margin: 24px
```

## Elevation & Depth

Hierarchy is communicated through **tonal layering** (`surface-dim` → `surface-container-low` → `surface-container` → `surface-container-high`) paired with crisp `1px` `outline-variant` ghost borders. No drop shadows or glassmorphism blurs are used on cards, keeping the technical hardware aesthetic sharp and distraction-free.

## Shapes

Controlled, slightly chamfered radii that mirror physical gaming hardware without feeling overly rounded or severe.

```yaml
rounded:
  sm: 6px
  DEFAULT: 8px
  md: 10px
  lg: 14px
  xl: 18px
  full: 9999px
```

## Motion & Micro-interaction

Fast, mechanical responsiveness. Toggles, tab switches, and preset chips snap within 120ms using `ease-out`, while stage activation highlights transition smoothly without layout shifts.

```yaml
motion:
  state-change:
    duration: 120ms
    delay: 0ms
    timingFunction: ease-out
  surface-enter:
    duration: 200ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
```

## Voice & Content Strategy

Written in concise, technical Brazilian Portuguese (`pt-BR`). Labels use direct hardware terminology (`Estágio`, `Perfil`, `Conectado`, `Aplicar`, `Ler do mouse`). Controls are scannable at a glance, and explanatory guidance is kept to a single compact note.

## Components

Os componentes são implementados diretamente em `ui/index.html`, com CSS, HTML
e JavaScript inline: classes CSS e funções de renderização (`uiDpi`, `uiLed`,
`uiPolling`, `uiProfiles`, `uiButtons`) no mesmo arquivo. Os arquivos em
`docs/mkp/tela-*.html` são referências visuais de design.

| Componente | Onde está em `ui/index.html` | Classes e estrutura |
|---|---|---|
| **Botão** | CSS global `button` / `button.primary` | `.info-btn`, `.current-btn`, `.presets button`, `.footer-actions button`, `.modal-close` |
| **Card** | Cards de layout e subcards | `.visual` (mouse + telemetria), `.panel`, `.subcard`, `.stage`, `.saved-item`, `.note` |
| **Slider e campo numérico** | DPI e controles de LED | `.stage input[type=range]`, `.dpi-edit input`, `.field input[type=range]`, `.field input[type=color]` |
| **Tabs** | Navegação principal | `.tabs` com `[data-tab]`, `.tabs button`, `.tabs button.on`, ícones SVG inline via `ICONS` |
| **Toggle** | Ativação de estágio DPI | `.switch` com `input[type=checkbox]` e `span` |
| **Segmentado e chips** | Brilho e modos salvos | `.seg button`, `.chips`, `.chip`, `.chip.on` |
| **Diálogos** | Mensagens e informações | `dialog.msg-dialog` (auto-fecha em 3 s), `dialog.info-modal` |
| **Listas** | Presets e botões | `.saved-list`, `.saved-item`, `.btn-list`, `.rate` |

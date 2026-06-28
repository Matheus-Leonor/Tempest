---
name: Mobile Data Instrument
colors:
  surface: '#141313'
  surface-dim: '#141313'
  surface-bright: '#3a3938'
  surface-container-lowest: '#0e0e0e'
  surface-container-low: '#1c1b1b'
  surface-container: '#201f1f'
  surface-container-high: '#2a2a29'
  surface-container-highest: '#353534'
  on-surface: '#e5e2e1'
  on-surface-variant: '#c5c7c2'
  inverse-surface: '#e5e2e1'
  inverse-on-surface: '#313030'
  outline: '#8f918d'
  outline-variant: '#444844'
  surface-tint: '#c6c7c3'
  primary: '#ffffff'
  on-primary: '#2f312e'
  primary-container: '#e2e3df'
  on-primary-container: '#636562'
  inverse-primary: '#5d5f5c'
  secondary: '#ffb4ab'
  on-secondary: '#690005'
  secondary-container: '#dc0015'
  on-secondary-container: '#ffece9'
  tertiary: '#ffffff'
  on-tertiary: '#352f2f'
  tertiary-container: '#ebe0e0'
  on-tertiary-container: '#6a6363'
  error: '#ffb4ab'
  on-error: '#690005'
  error-container: '#93000a'
  on-error-container: '#ffdad6'
  primary-fixed: '#e2e3df'
  primary-fixed-dim: '#c6c7c3'
  on-primary-fixed: '#1a1c1a'
  on-primary-fixed-variant: '#454745'
  secondary-fixed: '#ffdad6'
  secondary-fixed-dim: '#ffb4ab'
  on-secondary-fixed: '#410002'
  on-secondary-fixed-variant: '#93000a'
  tertiary-fixed: '#ebe0e0'
  tertiary-fixed-dim: '#cec4c4'
  on-tertiary-fixed: '#1f1a1b'
  on-tertiary-fixed-variant: '#4c4546'
  background: '#141313'
  on-background: '#e5e2e1'
  surface-variant: '#353534'
  bg-absolute: '#050505'
  surface-tile: '#111111'
  surface-muted: '#1D1D1D'
  text-secondary: '#A5A5A0'
  text-ghost: '#5F5F5A'
  grid-dot: '#303030'
  signal-orange: '#FF5A2F'
  signal-green: '#45DD83'
typography:
  display-dot:
    fontFamily: Space Grotesk
    fontSize: 64px
    fontWeight: '700'
    lineHeight: '1.1'
    letterSpacing: -0.05em
  headline-instrument:
    fontFamily: Hanken Grotesk
    fontSize: 32px
    fontWeight: '600'
    lineHeight: '1.2'
    letterSpacing: -0.02em
  body-reading:
    fontFamily: Hanken Grotesk
    fontSize: 16px
    fontWeight: '400'
    lineHeight: '1.5'
  label-mono:
    fontFamily: JetBrains Mono
    fontSize: 12px
    fontWeight: '500'
    lineHeight: '1.0'
    letterSpacing: 0.05em
  metadata-small:
    fontFamily: JetBrains Mono
    fontSize: 10px
    fontWeight: '400'
    lineHeight: '1.0'
rounded:
  sm: 0.25rem
  DEFAULT: 0.5rem
  md: 0.75rem
  lg: 1rem
  xl: 1.5rem
  full: 9999px
spacing:
  tile-gap: 1.5rem
  stream-width: 640px
  gutter-inner: 1rem
  margin-page: 2rem
---

## Brand & Style

This design system is an instrumental, personal interface built on the intersection of modern desktop precision (macOS/GNOME) and the tactile, sensory language of high-end mobile wearables. It rejects the "SaaS-standard" aesthetic in favor of a "Data Ledger" philosophy—where every interaction leaves a physical trace of productivity.

The brand personality is **Sober, Instrumental, and Minimalist**. It avoids celebration in favor of evidence. The UI does not congratulate the user; it visualizes the accumulation of their effort through density, motion, and form.

**Visual Movements:**
- **Minimalism:** Aggressive use of whitespace and a strict monochromatic foundation.
- **Tactile / Smartwatch:** Large, touch-optimized tiles and radial controls adapted for a desktop context.
- **Brutalism (Functional):** Use of dot grids, technical metadata, and "raw" information density to create a sense of systematic honesty.

## Colors

The system operates on a **Monochromatic Foundation** where color is reserved strictly for signaling state, urgency, or focus. The interface must remain fully functional and legible in pure black and white.

- **Primary:** High-contrast off-white for maximum legibility against dark backgrounds.
- **Background:** Absolute black (`#050505`) creates a void where "data matter" (dots and grids) can exist with high luminosity.
- **Signal Colors:** 
    - **Signal Red/Orange:** Used for active recording states, focus sessions, and critical alerts.
    - **Signal Green:** Used sparingly for "healthy" system states or successful completion markers within density fields.
- **Grid/Texture:** Low-contrast greys define the structural dot-fields that underpin the layout.

## Typography

The typography follows a **Three-Layer System** to distinguish between data, reading, and technical metadata.

1.  **Display (Dot-Matrix/Segment):** High-impact typeface for time, progress percentages, and day headers. It should evoke the Nothing Phone aesthetic or digital instrumentation.
2.  **Clean Sans (Reading):** A neutral, contemporary sans-serif for task titles and primary navigation. High legibility is the priority here.
3.  **Technical Mono:** Used for shortcuts, metadata (timestamps, file sizes), and "log" style information. This reinforces the "Instrument" feel of the UI.

## Layout & Spacing

The layout is **Instrumental and Stream-Centric**. It uses a fixed-width central column for the "Evidence Stream" while utilizing the periphery for "Pulse" tiles and summary instruments.

- **The Stream:** A disciplined 640px central column where tasks and events flow vertically.
- **Tile System:** A 12-column grid is used, but content is organized into "Tiles" (cards) that follow smartwatch proportions.
- **Density Fields:** Backgrounds often feature a functional dot-grid (8px or 16px intervals) that acts as a snap-target and a visual texture representing productive capacity.
- **Desktop Adaptation:** While the language is mobile-inspired, elements are spaced to ensure keyboard/shortcut efficiency.

## Elevation & Depth

Hierarchy is achieved through **Tonal Layering and Borders** rather than traditional drop shadows.

- **Flat Depth:** The background is absolute black. Surfaces (`#111111`) sit one level above. Secondary areas use `#1D1D1D`.
- **Low-Contrast Outlines:** Tiles are defined by subtle `1px` borders in `grid-dot` color rather than shadows.
- **Luminosity:** Importance is conveyed by the brightness of the element. "Active" data points glow or use Signal colors, while "Old/Muted" data recedes into the background greys.
- **Backdrop Blurs:** Used exclusively for temporary overlays (Capture window) to maintain focus on the instrument panel underneath.

## Shapes

The shape language is dominated by **Hyper-Rounded Tiles** and **Radial Elements**.

- **Tiles:** Use `rounded-lg` (1rem) as the base to mimic smartwatch and mobile OS widgets.
- **Radial Progress:** Circular gauges and dot-rings are used for time-tracking and daily goals.
- **Capsule Buttons:** Action triggers use a pill-shape to differentiate from informational tiles.

## Components

### Stream & Evidence
Each task is an "Event."
- **Pending:** An empty 12px circular ring.
- **Completed:** A filled white dot that contributes to the "Density Field."
- **Visual Weight:** Tasks completed earlier in the day lose luminosity (text-secondary), while active tasks remain high-contrast.

### Day Header
An instrumental block at the top of the stream.
- Includes a **Mini Density Field**: A 7x4 dot-matrix representing productivity slots.
- Large Dot-Matrix date display.

### Radial Menus
Contextual actions (Edit, Delete, Focus) appear in a 360-degree radial overlay around the cursor or active element. This is the primary mouse interaction model for "Object" manipulation.

### Pulse / Review Cards
Tiles used in the dashboard view.
- **24h Ring:** A radial dot-field showing activity spikes.
- **Summary Tile:** Oversized typography (Space Grotesk) for "Done" counts.

### Capture Instrument
A minimalist, centered input field. No labels, just a technical mono prompt. The input box uses a signal-orange 1px border when recording a task to signify "Active State."
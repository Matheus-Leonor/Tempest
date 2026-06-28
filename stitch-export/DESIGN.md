---
name: Monochrome Instrument
colors:
  surface: '#131313'
  surface-dim: '#131313'
  surface-bright: '#393939'
  surface-container-lowest: '#0e0e0e'
  surface-container-low: '#1b1b1b'
  surface-container: '#1f1f1f'
  surface-container-high: '#2a2a2a'
  surface-container-highest: '#353535'
  on-surface: '#e2e2e2'
  on-surface-variant: '#c4c7c8'
  inverse-surface: '#e2e2e2'
  inverse-on-surface: '#303030'
  outline: '#8e9192'
  outline-variant: '#444748'
  surface-tint: '#c6c6c7'
  primary: '#ffffff'
  on-primary: '#2f3131'
  primary-container: '#e2e2e2'
  on-primary-container: '#636565'
  inverse-primary: '#5d5f5f'
  secondary: '#c7c6c6'
  on-secondary: '#303031'
  secondary-container: '#464747'
  on-secondary-container: '#b5b5b5'
  tertiary: '#ffffff'
  on-tertiary: '#313030'
  tertiary-container: '#e5e2e1'
  on-tertiary-container: '#656464'
  error: '#ffb4ab'
  on-error: '#690005'
  error-container: '#93000a'
  on-error-container: '#ffdad6'
  primary-fixed: '#e2e2e2'
  primary-fixed-dim: '#c6c6c7'
  on-primary-fixed: '#1a1c1c'
  on-primary-fixed-variant: '#454747'
  secondary-fixed: '#e3e2e2'
  secondary-fixed-dim: '#c7c6c6'
  on-secondary-fixed: '#1b1c1c'
  on-secondary-fixed-variant: '#464747'
  tertiary-fixed: '#e5e2e1'
  tertiary-fixed-dim: '#c8c6c5'
  on-tertiary-fixed: '#1c1b1b'
  on-tertiary-fixed-variant: '#474746'
  background: '#131313'
  on-background: '#e2e2e2'
  surface-variant: '#353535'
typography:
  display-lg:
    fontFamily: Sora
    fontSize: 80px
    fontWeight: '700'
    lineHeight: 80px
    letterSpacing: -0.04em
  headline-lg:
    fontFamily: Sora
    fontSize: 32px
    fontWeight: '600'
    lineHeight: 40px
    letterSpacing: -0.02em
  headline-md:
    fontFamily: Sora
    fontSize: 24px
    fontWeight: '600'
    lineHeight: 32px
  body-lg:
    fontFamily: JetBrains Mono
    fontSize: 16px
    fontWeight: '400'
    lineHeight: 24px
  body-md:
    fontFamily: JetBrains Mono
    fontSize: 14px
    fontWeight: '400'
    lineHeight: 20px
  label-caps:
    fontFamily: JetBrains Mono
    fontSize: 11px
    fontWeight: '700'
    lineHeight: 16px
    letterSpacing: 0.1em
  code-sm:
    fontFamily: JetBrains Mono
    fontSize: 12px
    fontWeight: '400'
    lineHeight: 16px
  display-lg-mobile:
    fontFamily: Sora
    fontSize: 48px
    fontWeight: '700'
    lineHeight: 48px
rounded:
  sm: 0.25rem
  DEFAULT: 0.5rem
  md: 0.75rem
  lg: 1rem
  xl: 1.5rem
  full: 9999px
spacing:
  base: 4px
  unit: 8px
  container-padding: 24px
  gutter: 16px
  margin-edge: 32px
---

## Brand & Style

The design system is a high-fidelity utilitarian framework inspired by precision laboratory instruments and industrial display terminals. It prioritizes a "calm momentum"—a sense of steady progress without the anxiety of traditional gamification. The target audience is the focused professional or student who values clarity, tactile feedback, and systematic organization over decorative flair.

The visual style is a hybrid of **Minimalism** and **Brutalism**, characterized by:
- **Pure Functionalism:** Every element serves a purpose; decoration is achieved through structural repetition (dot-fields).
- **Tactile Digitality:** Using 1px hairlines and halftone textures to simulate physical screen hardware.
- **Instrument Aesthetics:** Layouts resemble control panels or logbooks rather than traditional websites.
- **Human Focus:** While the aesthetic is technical, the tone remains quiet and unobtrusive, avoiding aggressive "high-score" mechanics in favor of "evidence of work."

## Colors

This design system employs a strict monochrome palette. The exclusion of color (specifically reds, greens, and oranges) removes emotional bias from data, allowing the user to interpret their progress neutrally.

- **Primary (#FFFFFF):** Used for active text, high-priority icons, and "full" state indicators in dot-fields.
- **Secondary (#808080):** Used for deactivated states, secondary labels, and 1px hairline borders.
- **Tertiary (#1A1A1A):** Used for container backgrounds, hover states, and subtle grid lines.
- **Neutral (#000000):** The deep canvas background, ensuring maximum contrast and focus.

Surface hierarchy is achieved through value shifts (shades of gray) rather than hue. Halftone/dot-matrix patterns should be used to create perceived mid-tones without introducing new hex codes.

## Typography

Typography is split between a bold, geometric sans-serif for high-impact figures and a precise monospaced font for all functional data.

1.  **Sora (Display):** Used for massive date/time figures and primary headers. It should feel industrial and "heavy."
2.  **JetBrains Mono (Interface):** Used for everything else. The monospaced nature ensures that columns of data align perfectly, reinforcing the instrument aesthetic.

**Formatting Rules:**
- Use `label-caps` for all metadata (e.g., SYSTEM_ACTIVE, SHIFT 01).
- Use `code-sm` for timestamps and technical breadcrumbs.
- Large numerical figures should utilize a dot-matrix or halftone overlay effect where possible to simulate physical LED displays.

## Layout & Spacing

The layout is built on a **12-column fixed grid** with a prominent underlying visual guide.

- **The Grid Overlay:** A subtle 1px gray grid should be visible in the background of the main content area, acting as a "blueprint" for the UI.
- **Squircle Containers:** Main content blocks are contained within squircles (superellipses) with 1px hairline borders.
- **Safe Margins:** A generous 32px margin is maintained around the screen edge to evoke the bezel of a physical monitor.
- **Alignment:** All text elements must align to the baseline of the monospaced grid. Vertical rhythm is strictly enforced in 8px increments.

**Breakpoints:**
- **Desktop (1280px+):** Full 12-column display with side navigation.
- **Tablet (768px - 1279px):** 8-column display; navigation collapses to icons.
- **Mobile (<767px):** 4-column display; containers stack vertically; display fonts scale down significantly.

## Elevation & Depth

This design system rejects traditional shadows. Depth is communicated through **Tonal Layering** and **Line Weight**:

- **Layer 0 (Background):** Pure black (#000000) with a faint gray grid.
- **Layer 1 (Containers):** Deep charcoal (#0A0A0A) squircle with a 1px #333333 border.
- **Layer 2 (Active Elements):** Halftone textures or solid white (#FFFFFF) for elements that sit "above" the surface.
- **Interaction:** Hovering over a card does not lift it with a shadow; instead, the border color brightens to pure white (#FFFFFF) and the background may shift to a 10% white opacity tint.
- **Dot-Fields:** Progress is visualized as a field of dots. Empty states are 1px outlines; "momentum" states are semi-transparent; completed states are solid white.

## Shapes

The primary shape motif is the **Squircle**. While the mathematical roundedness is set to 2 (0.5rem base), the execution should favor a smoother superellipse curve rather than a standard corner radius where the technology permits.

- **Containers:** Large squircles for cards and modules.
- **Interactive Elements:** Small squircles for buttons and chips.
- **Progress Markers:** Perfect circles are used exclusively for dot-fields and "reward" textures to contrast against the structured, rectangular nature of the grid.

## Components

- **Buttons:** Rectangular squircles with 1px white borders. Text is always uppercase `label-caps`. No fill in default state; solid white fill with black text on hover.
- **Input Fields:** 1px bottom-border only, or a fully enclosed squircle with a subtle halftone "input area" background. Use a block cursor (█) for active focus.
- **Dot-Field Reward:** A 7x4 or 5x5 grid of circles. Filling these dots is the primary feedback mechanism. Active dots glow slightly using a CSS backdrop-blur rather than a drop-shadow.
- **Chips/Status:** Small squircles with monospaced labels. Status is indicated by a leading dot (●) or an empty circle (○).
- **Progress Stream:** Vertical or horizontal timelines using 1px dashed lines to connect events, maintaining the "logbook" feel.
- **Cards:** Must include a header area with metadata (e.g., ID: TS-001) separated by a 1px horizontal rule from the content.
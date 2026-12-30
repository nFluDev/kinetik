# Design system (approved 2026-12-30)
Reference implementation: [mockup](../design/mockup.html).

## Principles
Tiny, quiet, native-feeling. One job: show the number. No decoration.

## Color
| Token | Light | Dark |
|---|---|---|
| bg | #f6f6f7 | #1e1e20 |
| surface | #ffffff | #2a2a2d |
| text | #1c1c1e | #f2f2f4 |
| muted | #6e6e73 | #a1a1a8 |
| line | #e2e2e6 | #3a3a3f |
| accent | #0a74ff | #0a84ff |
| warn | #b25000 | #ff9f0a |
Title buttons: close #ff5f57, minimize #febc2e, pin = accent (hollow when off, filled when on).

## Type
System font (SF Pro). Numbers use tabular figures. Value 40px/600, unit 11px/600 uppercase, body 13px.

## Space and shape
4px grid. Window radius 12, control radius 6. Mini window 168x104.

## Symbol (approved: A, "fast key")
Monochrome template image in the menu bar; also the base of the app icon. SVG, viewBox 0 0 18 18, stroke 1.6, round caps/joins, no fill:
`M1 6h4 M0 9h5 M1 12h4`, rect x7 y3.5 w10 h11 rx2.5, `M10.5 11h3`.
Inset by the stroke width when exporting so nothing clips at x=0.

## Motion
Value updates 4x per second without animation. Sparkline not included.

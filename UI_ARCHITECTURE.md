# UI-05.2 — GUI Architecture & Design System

DEC-021, approved by maintainer 2026-11-29. Base for A: b42bd4a3c7f6a233fead818a1484dea5f9b9aa63. Separate PRs A–G, no merge before review and explicit approval.

## Approved decisions

1. Retain Rust + egui/eframe.
2. Centralize layout policy.
3. Build a layered UI component library.
4. Introduce design tokens and compact/standard density.
5. Separate GUI and application state incrementally.
6. Use typed RU/EN localization and structured message parameters.
7. Persist user layout.
8. Preserve virtualization of 100,000 results.
9. Preserve Windows-first CI and existing Performance Baseline.
10. Implement A–G in separate PRs.

## Architecture boundaries

Target layers: shell (layout/navigation/toolbar/status), design (tokens/theme/typography/density), primitives, composite widgets, engineering components/views, inspector, localization, GUI state/preferences. Move code incrementally when its responsibility changes; no bulk file relocation or framework migration. Existing App coordinates services, Command Dispatcher guards commands, InputCache validates scope, ResultsStore owns observations, ResultsProjection owns cached indices, SelectionState owns selection. Do not duplicate these models. No scanner behavior, profile/export schema, dependency, CI gate or baseline changes in A.

## Staged implementation

| Stage | Deliverable |
|---|---|
| A | Pure layout policy, adaptive shell and geometry tests |
| B | Design tokens, independent compact/standard density |
| C | Buttons, inputs, tabs, panels, tables, engineering components |
| D | GUI state boundaries, stable widget IDs, command routing |
| E | Typed RU/EN messages and coverage |
| F | Versioned layout preferences and restore/reset |
| G | Integrated geometry, keyboard, DPI, contrast, persistence and performance QA |

## A — implemented policy

All dimensions are egui logical points, not physical pixels. Navigation remains 44/176 (fixed across densities in DEC-029 stage 6); discovery 280–460 with preferred 300 and actual available-width clamp. Preferred result widths are 720 Devices and 600 Ports (column minimum sums 685 and 545 plus spacing); 24 points reserve for margins/scrollbars. Right inspector 280, available only for result routes with selection and when remaining space after navigation and actual discovery allocation fits the preferred result width + inspector + allowance. Otherwise inline inspector is collapsible with scroll content bounded by 35% of remaining height, max 180. No selection/non-result routes reserve no inspector.

Preferred widths are targets, not guarantees at narrow viewports. The supported 880-point minimum may require horizontal table scrolling; no columns or scan controls are removed. Panel resize state is still egui session state; persistent layout, docking, column redesign and density are not implemented in A. Real widget margins may differ from the conservative allowance; verify geometry on Windows.

## Acceptance matrix

| ID | Check | Evidence |
|---|---|---|
| LA-01 | Discovery bounds and preferred central width at 880/1180/1440/1920, both nav states and table modes | Unit policy tests |
| LA-02 | Inspector right/inline exact threshold, view-specific behavior | Unit policy tests |
| LA-03 | No inspector without selection or on non-result route | Unit policy tests |
| LA-04 | Inline scroll height bounded; results remain accessible | Unit policy and manual expanded inspector |
| LA-05 | Resize discovery and window; expand/collapse nav; switch routes and table modes; selection and scan draft preserved | Headless adaptive matrix + existing regressions + manual |
| LA-06 | Light/Dark, RU/EN, Windows 100/125/150/200%; check clipping, scroll and keyboard at minimum size | Manual, NOT RUN |
| LA-07 | Existing 100k virtualization, steady/live performance and mandatory Quality Gate unchanged | Exact-head CI |
| LA-08 | No scan lifecycle, scope, profile/export or preference schema regression | Existing CI + manual |

Local authoring environment has no Rust toolchain; fmt/preflight/build not executed locally. Exact-head CI is required, and native Windows QA is not replaced by passing unit tests. UI-05.1 outstanding localization/appearance/DPI/preferences and ENG-01.D4 remain open.

## Approved GUI follow-up and Discovery coordination (DEC-024)

A merged (#30); visual smoke evidence exists; DPI/keyboard/persistence/full localization still open. B: interactive IP_PORT Design Lab, design tokens, typography, compact/standard density independent of palette. C: vector icons including table expansion/sort/quick actions/RTT, reusable controls, semantically distinct host and endpoint rows without losing virtualization. D: typed state and commands. E: complete RU/EN typed messages, preserve raw technical data. F: persist layout, density, panel widths, reset and restart. G: geometry, Windows DPI 100/125/150/200, both themes/languages, accessibility and performance acceptance. All remain separate PRs. B follows DISC-01.D in the approved sequence; coordinate C–G with DISC-01.E, not a bulk rewrite. Approved Network Context Lab interface concept: friendly adapter name, source IP/prefix, MAC, type, link rate, gateways, actual method availability and explicit degraded state, Auto/manual modes retained. Data foundation B.1–B.2 does not implement this GUI. See [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md).

## DEC-025 visual defects

C must unify all pictograms (navigation, sort, expansion, quick actions, diagnostics) under an embedded vector icon library; no runtime external fetch or missing glyph dependency. Separate host/endpoint semantics and retain virtualization. E typed full RU/EN. See [ROADMAP.md](ROADMAP.md).

## DEC-029 — revised UI delivery sequence

Follow the seven independent PRs in [ROADMAP.md](ROADMAP.md) with stage 1 scope/impact first. Existing A–G design and acceptance obligations remain open unless independently verified; previous cross-track UI order is superseded. No layout engine or virtualization change in stage 1. Preserve 880×560, adaptive inspector, RU/EN and ≥4.5:1 text contrast in every appearance.

## DEC-029 / Stage 2 — status

`ui::scan_progress` owns lifecycle and rolling completion samples; `ui::status_bar` formats bilingual labels and fits a prefix of measured text widths in the existing global bottom panel. State, progress, rate and ETA precede outcomes and stored count. All segments and latest operation message are available on hover even when hidden. `App` continues to own authoritative totals and ProbeCounts; no changes to panel placement or table projections.

DEC-029 stage 6 implements the density/typography token portion of UI-05.2.B across the existing workspace; navigation widths and adaptive geometry policy are deliberately unchanged. Design Lab, remaining localization, persistent layout and native DPI acceptance remain independently tracked; unified settings migration was completed in stage 7 below. No framework migration or new dependencies.


DEC-029 stage 7 consolidates only existing live UI preferences in the typed AppSettings owner and versioned settings.json. Legacy migration and the serial background writer live in preferences.rs; theme tokens, navigation logic and layout policy are unchanged. Persistent layout (F), Design Lab, remaining localization and manual Windows acceptance remain separate.

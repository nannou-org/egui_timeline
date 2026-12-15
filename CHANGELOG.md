# Changelog

## 0.4.1

### Added

- `SetPlayhead::playhead_drag_at` shows a playhead that reports a drag as a seek tick, with `Playhead::grab_margin` and `Playhead::handle`.
- `TracksCtx::group` lays out the rows of one group, and `Playhead::rows` limits a playhead to them.
- `ruler::musical_with_labels` takes the text of each ruler label from the caller.

### Fixed

- A horizontal scroll pans the axis the way egui scrolls content. A scroll that moves the content left shows later ticks.

## 0.4.0

### Added

- `Meter` and `TimeAxis` for uniform musical geometry and a caller-owned absolute integer-tick viewport.
- Opt-in `show_with_axis`, `paint_grid_with_axis`, `ruler::musical_with_axis`, and `playhead_at` APIs.
- Straight and triplet division chains, adaptive ranked grid steps, labelled ruler output, and neutral styles.
- A runnable eframe example and headless integration tests.

### Changed

- Updated `egui` and `eframe` to 0.34 and `egui_plot` to 0.35.

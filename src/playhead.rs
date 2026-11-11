//! Timeline playhead widgets.

use crate::{ruler::MusicalInfo, PlayheadStyle, TimeAxis};

/// Provides a playhead position and musical scale.
pub trait Info: MusicalInfo {
    /// Returns the playhead offset from the left edge of the visible timeline.
    fn playhead_ticks(&self) -> f32;
}

/// Handles playhead movement.
pub trait Interaction {
    /// Sets the playhead offset from the left edge of the visible timeline.
    fn set_playhead_ticks(&mut self, ticks: f32);
}

/// Combines playhead information and interaction.
pub trait PlayheadApi: Info + Interaction {}

impl<T> PlayheadApi for T where T: Info + Interaction {}

/// Timeline playhead configuration.
pub struct Playhead {
    extend_beyond_last_track: f32,
    extend_to_available_height: bool,
    width: f32,
    rows: Option<egui::Rangef>,
    grab_margin: f32,
    handle: Option<egui::Vec2>,
}

/// The result of showing a playhead that drags.
pub struct PlayheadResponse {
    /// The response of the grab area.
    pub response: egui::Response,
    /// Unsnapped absolute tick under the pointer during a drag, clamped to
    /// the visible timeline and to zero.
    pub seek: Option<i64>,
}

impl Playhead {
    /// Default extension below the final laid-out row.
    pub const DEFAULT_EXTEND_BEYOND_LAST_TRACK: f32 = 0.0;
    /// Whether the default playhead spans all available timeline height.
    pub const DEFAULT_EXTEND_TO_AVAILABLE_HEIGHT: bool = false;
    /// Default painted and interactive width in screen points.
    pub const DEFAULT_WIDTH: f32 = 1.0;
    /// Default distance on each side of the line that also starts a drag.
    pub const DEFAULT_GRAB_MARGIN: f32 = 3.0;

    /// Creates a playhead with the default geometry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Chooses whether the line reaches the timeline's available bottom edge.
    pub fn extend_to_available_height(mut self, extend: bool) -> Self {
        self.extend_to_available_height = extend;
        self
    }

    /// Extends the line below the last row when available-height mode is off.
    pub fn extend_beyond_last_track(mut self, extension: f32) -> Self {
        self.extend_beyond_last_track = extension;
        self
    }

    /// Sets the painted and interactive width in screen points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Restricts the line to a vertical screen range of scrollable rows, as
    /// [`TracksCtx::group`](crate::TracksCtx::group) returns. The line is
    /// clipped to the visible track region, and the extension settings do
    /// not apply.
    pub fn rows(mut self, rows: egui::Rangef) -> Self {
        self.rows = Some(rows);
        self
    }

    /// Sets the distance on each side of the line that also starts a drag.
    /// Only [`SetPlayhead::playhead_drag_at`](crate::SetPlayhead::playhead_drag_at)
    /// uses it.
    pub fn grab_margin(mut self, margin: f32) -> Self {
        self.grab_margin = margin;
        self
    }

    /// Adds a filled handle of the given size at the top of the line.
    pub fn handle(mut self, size: egui::Vec2) -> Self {
        self.handle = Some(size);
        self
    }

    /// Returns the painted playhead rectangle for the current row layout.
    /// `tracks` is the vertical range of the laid-out scrollable rows. The
    /// rectangle has no height when the rows of the playhead are out of view.
    fn rect(&self, x: f32, timeline_rect: egui::Rect, tracks: egui::Rangef) -> egui::Rect {
        let half_width = self.width * 0.5;
        let (top, bottom) = match self.rows {
            Some(rows) => {
                let top = rows.min.max(tracks.min);
                (top, rows.max.min(tracks.max).max(top))
            }
            None if self.extend_to_available_height => {
                (timeline_rect.top(), timeline_rect.bottom())
            }
            None => (
                timeline_rect.top(),
                tracks.max + self.extend_beyond_last_track,
            ),
        };
        egui::Rect::from_min_max(
            egui::pos2(x - half_width, top),
            egui::pos2(x + half_width, bottom),
        )
    }

    /// Returns the handle rectangle at the top of the painted line.
    fn handle_rect(&self, line: egui::Rect) -> Option<egui::Rect> {
        self.handle.map(|size| {
            egui::Rect::from_min_size(egui::pos2(line.center().x - size.x * 0.5, line.top()), size)
        })
    }

    /// Paints the line and its handle in one flat colour.
    fn paint(&self, ui: &egui::Ui, line: egui::Rect, color: egui::Color32) {
        let painter = ui.painter();
        painter.rect_filled(line, egui::CornerRadius::ZERO, color);
        if let Some(handle) = self.handle_rect(line) {
            painter.rect_filled(handle, egui::CornerRadius::same(2), color);
        }
    }
}

impl Default for Playhead {
    /// Returns a one-point-wide playhead with no extra extension.
    fn default() -> Self {
        Self {
            extend_beyond_last_track: Self::DEFAULT_EXTEND_BEYOND_LAST_TRACK,
            extend_to_available_height: Self::DEFAULT_EXTEND_TO_AVAILABLE_HEIGHT,
            width: Self::DEFAULT_WIDTH,
            rows: None,
            grab_margin: Self::DEFAULT_GRAB_MARGIN,
            handle: None,
        }
    }
}

/// Shows the callback-driven playhead.
pub fn set(
    ui: &mut egui::Ui,
    api: &mut dyn PlayheadApi,
    timeline_rect: egui::Rect,
    tracks_bottom: f32,
    playhead: Playhead,
) -> egui::Response {
    let playhead_x = timeline_rect.left() + api.playhead_ticks() / api.ticks_per_point();
    let tracks = egui::Rangef::new(timeline_rect.top(), tracks_bottom);
    let rect = playhead.rect(playhead_x, timeline_rect, tracks);
    let mut response = ui.allocate_rect(rect, egui::Sense::click_and_drag());

    if response.clicked() || response.dragged() {
        if let Some(position) = response.interact_pointer_pos() {
            let visible_ticks = api.ticks_per_point() * timeline_rect.width();
            let tick = (((position.x - timeline_rect.min.x) / timeline_rect.width())
                * visible_ticks)
                .max(0.0);
            api.set_playhead_ticks(tick);
            response.mark_changed();
        }
    }

    if timeline_rect.x_range().contains(playhead_x) {
        let visuals = ui.style().interact(&response);
        let stroke = egui::Stroke {
            width: 0.5,
            ..visuals.fg_stroke
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::ZERO,
            visuals.bg_fill,
            stroke,
            egui::StrokeKind::Middle,
        );
    }

    response
}

/// Paints a hover-only playhead at an absolute tick.
pub(crate) fn paint_at(
    ui: &mut egui::Ui,
    axis: &TimeAxis,
    tick: i64,
    timeline_rect: egui::Rect,
    tracks: egui::Rangef,
    playhead: Playhead,
    style: &PlayheadStyle,
) -> egui::Response {
    let x = axis.tick_to_x(timeline_rect, tick);
    let rect = playhead.rect(x, timeline_rect, tracks);
    let response = ui.allocate_rect(rect, egui::Sense::hover());
    if timeline_rect.x_range().contains(x) && rect.height() > 0.0 {
        playhead.paint(ui, rect, style.color);
    }
    response
}

/// Shows a playhead at an absolute tick that reports a drag as a seek.
pub(crate) fn drag_at(
    ui: &mut egui::Ui,
    axis: &TimeAxis,
    tick: i64,
    timeline_rect: egui::Rect,
    tracks: egui::Rangef,
    playhead: Playhead,
    style: &PlayheadStyle,
) -> PlayheadResponse {
    let x = axis.tick_to_x(timeline_rect, tick);
    let rect = playhead.rect(x, timeline_rect, tracks);
    let visible = timeline_rect.x_range().contains(x) && rect.height() > 0.0;
    let margin = if playhead.grab_margin.is_finite() {
        playhead.grab_margin.max(0.0)
    } else {
        0.0
    };
    let grab = playhead
        .handle_rect(rect)
        .map_or(rect, |handle| rect.union(handle))
        .expand2(egui::vec2(margin, 0.0));
    let sense = if visible {
        egui::Sense::drag()
    } else {
        egui::Sense::hover()
    };
    let response = ui
        .allocate_rect(grab, sense)
        .on_hover_and_drag_cursor(egui::CursorIcon::ResizeHorizontal);
    let seek = response
        .dragged()
        .then(|| response.interact_pointer_pos())
        .flatten()
        .map(|position| {
            let x = position
                .x
                .clamp(timeline_rect.left(), timeline_rect.right());
            axis.x_to_tick(timeline_rect, x).max(0)
        });
    if visible {
        playhead.paint(ui, rect, style.color);
    }
    PlayheadResponse { response, seek }
}

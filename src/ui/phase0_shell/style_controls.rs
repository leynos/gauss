//! Stroke/fill style controls for the Phase 0 shell.
//!
//! Phase 0 uses `gpui-component`’s `ColorPicker` to provide a ready-made UI for
//! editing colours. When a shape is selected, changes apply to the selected
//! shapes via `Command::SetStyle` so they participate in document undo/redo.

use gpui::{AppContext as _, Context, Hsla, ParentElement as _, Styled as _, Window, div};
use gpui_component::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState};

use super::Phase0Shell;
use crate::{
    i18n::MessageId,
    model::{Command, Paint, PaintStyle, Rgba, SelItem, ShapeId, StyleChange},
};

impl Phase0Shell {
    /// Lazily initialise stroke and fill colour picker state.
    ///
    /// Uses the current style as each picker default and subscribes to picker
    /// change events exactly once. `window` and `cx` are passed to GPUI and
    /// `gpui-component` constructors that require active UI context.
    pub(super) fn ensure_style_pickers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.stroke_picker.is_some() && self.fill_picker.is_some() {
            return;
        }

        let stroke_default = self
            .state
            .current_style
            .stroke
            .as_solid()
            .map(model_rgba_to_hsla);
        let fill_default = self
            .state
            .current_style
            .fill
            .as_solid()
            .map(model_rgba_to_hsla);

        let stroke_state = cx.new(|picker_cx| {
            let mut state = ColorPickerState::new(window, picker_cx);
            if let Some(default_value) = stroke_default {
                state = state.default_value(default_value);
            }
            state
        });

        let fill_state = cx.new(|picker_cx| {
            let mut state = ColorPickerState::new(window, picker_cx);
            if let Some(default_value) = fill_default {
                state = state.default_value(default_value);
            }
            state
        });

        let stroke_sub = cx.subscribe_in(
            &stroke_state,
            window,
            |shell, _emitter, event: &ColorPickerEvent, _window, view_cx| {
                if shell.handle_stroke_picker_event(event) {
                    view_cx.notify();
                }
            },
        );
        let fill_sub = cx.subscribe_in(
            &fill_state,
            window,
            |shell, _emitter, event: &ColorPickerEvent, _window, view_cx| {
                if shell.handle_fill_picker_event(event) {
                    view_cx.notify();
                }
            },
        );

        self.stroke_picker = Some(stroke_state);
        self.fill_picker = Some(fill_state);
        self.style_picker_subscriptions.push(stroke_sub);
        self.style_picker_subscriptions.push(fill_sub);
    }

    /// Build the stroke/fill colour picker row.
    ///
    /// Returns loading text for either picker that has not yet been
    /// initialised by [`Self::ensure_style_pickers`].
    pub(super) fn style_picker_row(&self) -> impl gpui::IntoElement {
        // Resolve only the text each picker displays, so a missing loading
        // message cannot warn when its picker is already initialised.
        let stroke_picker = self.stroke_picker.as_ref().map(|state| {
            let label = self.localize_or_key(&MessageId::style_stroke());
            #[cfg(test)]
            super::control_text::record("stroke", &label);
            ColorPicker::new(state).label(label)
        });
        let fill_picker = self.fill_picker.as_ref().map(|state| {
            let label = self.localize_or_key(&MessageId::style_fill());
            #[cfg(test)]
            super::control_text::record("fill", &label);
            ColorPicker::new(state).label(label)
        });

        let mut row = div().flex().items_center().gap_2();
        if let Some(picker) = stroke_picker {
            row = row.child(picker);
        } else {
            let label = self.localize_or_key(&MessageId::style_stroke_loading());
            #[cfg(test)]
            super::control_text::record("stroke", &label);
            row = row.child(label);
        }

        if let Some(picker) = fill_picker {
            row = row.child(picker);
        } else {
            let label = self.localize_or_key(&MessageId::style_fill_loading());
            #[cfg(test)]
            super::control_text::record("fill", &label);
            row = row.child(label);
        }

        row
    }

    /// Apply a stroke colour given in GPUI colour space.
    fn apply_stroke_colour_inner(&mut self, colour: Option<Hsla>) -> bool {
        let stroke = colour.map(hsla_to_model_rgba);
        self.apply_style_update(StyleUpdate::Stroke(stroke))
    }

    /// Apply a fill colour given in GPUI colour space.
    fn apply_fill_colour_inner(&mut self, colour: Option<Hsla>) -> bool {
        let fill = colour.map(hsla_to_model_rgba);
        self.apply_style_update(StyleUpdate::Fill(fill))
    }

    /// Apply a new stroke colour to the current selection.
    ///
    /// This is a small public API so headless `#[gpui::test]` integration tests
    /// can drive style changes without relying on brittle palette UI
    /// hit-testing.
    #[cfg(any(test, feature = "test-support", coverage, coverage_nightly))]
    pub fn apply_stroke_colour(&mut self, colour: Option<Hsla>) -> bool {
        self.apply_stroke_colour_inner(colour)
    }

    /// Apply a new fill colour to the current selection.
    ///
    /// See [`Self::apply_stroke_colour`] for why this method is public.
    #[cfg(any(test, feature = "test-support", coverage, coverage_nightly))]
    pub fn apply_fill_colour(&mut self, colour: Option<Hsla>) -> bool {
        self.apply_fill_colour_inner(colour)
    }

    /// Apply a stroke colour reported by the stroke colour picker.
    fn handle_stroke_picker_event(&mut self, event: &ColorPickerEvent) -> bool {
        match event {
            ColorPickerEvent::Change(value) => self.apply_stroke_colour_inner(*value),
        }
    }

    /// Apply a fill colour reported by the fill colour picker.
    fn handle_fill_picker_event(&mut self, event: &ColorPickerEvent) -> bool {
        match event {
            ColorPickerEvent::Change(value) => self.apply_fill_colour_inner(*value),
        }
    }

    /// Apply a style change to the selection, or to the current style when
    /// nothing is selected.
    ///
    /// Only shapes whose style actually changes are included in the command.
    /// With no selection this always returns `true`, even when the requested
    /// value already matches the current style; otherwise the return value
    /// reports whether the style-change command succeeded.
    fn apply_style_update(&mut self, update: StyleUpdate) -> bool {
        let selected_shapes = self.selected_shape_ids_for_style();
        if selected_shapes.is_empty() {
            update.apply_to_style(&mut self.state.current_style);
            return true;
        }

        let mut changes = Vec::new();
        for shape_id in selected_shapes {
            let Some(shape) = self.state.document.shape(shape_id) else {
                continue;
            };

            let from = shape.style.clone();
            let mut to = from.clone();
            update.apply_to_style(&mut to);

            if from == to {
                continue;
            }

            changes.push(StyleChange { shape_id, from, to });
        }

        if changes.is_empty() {
            return false;
        }

        self.apply_command(Command::SetStyle { changes }).is_ok()
    }

    /// Collect the distinct shape IDs referenced by the current selection.
    ///
    /// Anchor, handle, and segment selections all resolve to their owning
    /// shape, so each shape appears at most once.
    fn selected_shape_ids_for_style(&self) -> Vec<ShapeId> {
        use std::collections::HashSet;

        let mut seen = HashSet::new();
        let mut ids = Vec::new();
        for item in &self.state.selection.items {
            let shape_id = shape_id_for_selection_item(item);
            if seen.insert(shape_id) {
                ids.push(shape_id);
            }
        }
        ids
    }
}

/// A pending stroke or fill style change.
#[derive(Clone, Copy, Debug)]
enum StyleUpdate {
    /// Replace the stroke paint; `None` leaves it transparent or unset.
    Stroke(Option<Rgba>),
    /// Replace the fill paint; `None` leaves it transparent or unset.
    Fill(Option<Rgba>),
}

impl StyleUpdate {
    /// Write this update into the supplied paint style.
    const fn apply_to_style(self, style: &mut PaintStyle) {
        match self {
            Self::Stroke(stroke) => {
                style.stroke = Paint::from_solid(stroke);
            }
            Self::Fill(fill) => {
                style.fill = Paint::from_solid(fill);
            }
        }
    }
}

/// Return the shape that owns a selection item.
const fn shape_id_for_selection_item(item: &SelItem) -> ShapeId {
    match item {
        SelItem::Shape(shape)
        | SelItem::Anchor { shape, .. }
        | SelItem::HandleIn { shape, .. }
        | SelItem::HandleOut { shape, .. }
        | SelItem::Segment { shape, .. } => *shape,
    }
}

/// Convert a model-layer RGBA colour into GPUI's HSLA representation.
fn model_rgba_to_hsla(color: Rgba) -> Hsla {
    let packed = (u32::from(color.r) << 24)
        | (u32::from(color.g) << 16)
        | (u32::from(color.b) << 8)
        | u32::from(color.a);
    let rgba = gpui::rgba(packed);
    Hsla::from(rgba)
}

/// Convert a GPUI HSLA colour into the model-layer RGBA representation.
fn hsla_to_model_rgba(color: Hsla) -> Rgba {
    let rgba = gpui::Rgba::from(color);
    let packed: u32 = rgba.into();
    let r = ((packed >> 24) & 0xff) as u8;
    let g = ((packed >> 16) & 0xff) as u8;
    let b = ((packed >> 8) & 0xff) as u8;
    let a = (packed & 0xff) as u8;
    Rgba::new(r, g, b, a)
}

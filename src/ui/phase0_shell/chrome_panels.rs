//! Header and status bar panels for the Phase 1 chrome layout.

use gpui::{div, prelude::*};

use super::{
    Phase0Shell,
    chrome_palette::{chrome_border, chrome_muted_text, chrome_panel, chrome_text},
    icon_button::{IconButtonState, icon_button},
};
use crate::{i18n::MessageId, ui::UiIcon};

impl Phase0Shell {
    /// Build the document header panel.
    ///
    /// The header contains the localised document title placeholder,
    /// alignment controls, zoom controls, snap control, and zoom ratio label.
    pub(super) fn document_header(&self) -> impl gpui::IntoElement {
        let title = self.localize_or_key(&MessageId::doc_untitled());
        #[cfg(test)]
        super::control_text::record("title", &title);
        div()
            .flex()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
            .bg(chrome_panel())
            .border_b_1()
            .border_color(chrome_border())
            .text_color(chrome_text())
            .child(div().text_sm().child(title))
            .child(self.alignment_buttons())
    }

    /// Build the status bar panel for tool and file operation feedback.
    ///
    /// `mode_status_line` is the localised tool and edge-mode status text.
    /// `file_status_line` is an optional localised file operation message.
    /// The returned element includes status controls and fixed status labels.
    pub(super) fn status_bar(
        &self,
        mode_status_line: String,
        file_status_line: Option<String>,
    ) -> impl gpui::IntoElement {
        let left = div()
            .flex()
            .items_center()
            .gap_2()
            .child(icon_button(
                "zoom-out",
                UiIcon::ZoomOut,
                IconButtonState::Placeholder,
                Some(self.localize_or_key(&MessageId::status_zoom_out())),
            ))
            .child(icon_button(
                "zoom-in",
                UiIcon::ZoomIn,
                IconButtonState::Placeholder,
                Some(self.localize_or_key(&MessageId::status_zoom_in())),
            ))
            .child(icon_button(
                "zoom-area",
                UiIcon::ZoomArea,
                IconButtonState::Placeholder,
                Some(self.localize_or_key(&MessageId::status_zoom_area())),
            ))
            .child(icon_button(
                "snap-to-grid",
                UiIcon::SnapToGrid,
                IconButtonState::Placeholder,
                Some(self.localize_or_key(&MessageId::status_snap_grid())),
            ));

        let mut right = div()
            .flex()
            .items_center()
            .gap_3()
            .text_sm()
            .text_color(chrome_muted_text())
            .child(mode_status_line);

        if let Some(status) = file_status_line {
            right = right.child(status);
        }

        right = right
            .child(self.localize_or_key(&MessageId::status_zoom_ratio_1_1()))
            .child(self.localize_or_key(&MessageId::status_plain_text()));

        div()
            .id("status-bar")
            .debug_selector(|| "#status-bar".to_owned())
            .flex()
            .items_center()
            .justify_between()
            .px_3()
            .py_2()
            .bg(chrome_panel())
            .border_t_1()
            .border_color(chrome_border())
            .child(left)
            .child(right)
    }

    /// Build the row of alignment buttons for the style controls.
    fn alignment_buttons(&self) -> impl gpui::IntoElement {
        let buttons = [
            (
                "align-left",
                UiIcon::AlignHorizontalLeft,
                MessageId::align_left(),
            ),
            (
                "align-center",
                UiIcon::AlignHorizontalCenter,
                MessageId::align_centre(),
            ),
            (
                "align-right",
                UiIcon::AlignHorizontalRight,
                MessageId::align_right(),
            ),
            (
                "align-top",
                UiIcon::AlignVerticalTop,
                MessageId::align_top(),
            ),
            (
                "align-middle",
                UiIcon::AlignVerticalCenter,
                MessageId::align_middle(),
            ),
            (
                "align-bottom",
                UiIcon::AlignVerticalBottom,
                MessageId::align_bottom(),
            ),
        ];

        let mut row = div().flex().items_center().gap_2();
        for (id, icon, msg_id) in buttons {
            let tooltip = self.localize_or_key(&msg_id);
            row = row.child(icon_button(
                id,
                icon,
                IconButtonState::Placeholder,
                Some(tooltip),
            ));
        }
        row
    }
}

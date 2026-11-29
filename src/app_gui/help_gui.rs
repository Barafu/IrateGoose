use eframe::egui;
use egui_commonmark::commonmark_str;

use super::{AppGUI, GITHUB_LINK_TITLE, PROJECT_REPOSITORY};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Width of the description label in the Links section, so the Download and
/// Copy to clipboard buttons of every row line up vertically.
const LINK_LABEL_WIDTH: f32 = 240.0;

/// A downloadable IR file collection shown as a row in the Links section.
struct HelpLink {
    /// Short description shown as the row label.
    description: &'static str,
    /// URL opened by Download and copied by Copy to clipboard.
    url: &'static str,
}

/// IR file collections offered on the Help tab.
const HELP_LINKS: &[HelpLink] = &[
    HelpLink {
        description: "Small collection (27 Mb)",
        url: "https://s3.ru1.storage.beget.cloud/d1952d03d5d6-hrir-collection/HRIR_collection_small.tar.zstd",
    },
    HelpLink {
        description: "Full collection (153 Mb)",
        url: "https://s3.ru1.storage.beget.cloud/d1952d03d5d6-hrir-collection/HRIR_collection_full.tar.zstd",
    },
    HelpLink {
        description: "Alternative link (mega.nz)",
        url: "https://mega.nz/folder/zPx2jAxK#icrUEYHI6St-7m8nUgqcrg",
    },
];

impl<'a> AppGUI<'a> {
    /// Renders the help tab content: About, Links, and the help markdown file.
    pub(crate) fn render_help(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                if self.help_scroll_to_top {
                    ui.scroll_to_cursor(Some(egui::Align::TOP));
                    self.help_scroll_to_top = false;
                }

                // About section
                ui.heading("About");
                ui.label(format!("Irate Goose v{}", VERSION));
                ui.hyperlink_to(GITHUB_LINK_TITLE, PROJECT_REPOSITORY);

                ui.separator();

                // Links section
                ui.heading("Links");
                Self::render_help_links(ui);

                ui.separator();

                // Render the help markdown file
                commonmark_str!(ui, &mut self.help_cache, "docs/goose_help.md");
            });
    }

    /// Renders one row per IR file link: a fixed-width description followed by
    /// Download and Copy to clipboard buttons.
    fn render_help_links(ui: &mut egui::Ui) {
        for link in HELP_LINKS {
            ui.horizontal(|ui| {
                // A fixed-width child UI keeps the label left-aligned while
                // reserving the same space for every row.
                ui.allocate_ui_with_layout(
                    egui::vec2(LINK_LABEL_WIDTH, ui.spacing().interact_size.y),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        // Without this the child UI shrinks to the text width,
                        // which would misalign the buttons between rows.
                        ui.set_min_width(LINK_LABEL_WIDTH);
                        ui.add(egui::Label::new(link.description).truncate());
                    },
                );
                if ui.button("Download").clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(link.url));
                }
                // The URL itself is only revealed on hover.
                if ui
                    .button("Copy to clipboard")
                    .on_hover_text(link.url)
                    .clicked()
                {
                    ui.ctx().copy_text(link.url.to_string());
                }
            });
        }
    }
}

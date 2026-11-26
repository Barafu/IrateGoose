use eframe::egui;
use log::{error, info};
use rfd::FileDialog;
use std::path::PathBuf;

use super::AppGUI;
use crate::app_gui::theme::resolve_theme;
use crate::settings::{DEFAULT_SERVICE_RESTART_COMMAND, DEFAULT_VIRTUAL_DEVICE_NAME};

/// Common minimum width (in points) of the single-line text edits in the
/// Options tab, so all fields look consistent when empty or short.
const MIN_TEXT_EDIT_WIDTH: f32 = 240.0;

/// Extra width added on top of the displayed content when stretching a text
/// edit, so the caret at the end of the text never sits on the very edge.
const TEXT_EDIT_EXTRA_WIDTH: f32 = 24.0;

/// Horizontal and vertical padding of the Apply button in the Options footer,
/// used to match the size of the "Create device" button on the Files tab.
const APPLY_BUTTON_PADDING_X: f32 = 16.0;
const APPLY_BUTTON_PADDING_Y: f32 = 12.0;

impl<'a> AppGUI<'a> {
    /// Generate display text for a sink (two lines).
    /// First line: node.nick if present, else node.name.
    /// Second line: node.name.
    fn sink_display_text(sink: &std::collections::HashMap<String, String>) -> String {
        let node_name = sink
            .get("node.name")
            .filter(|s| !s.is_empty())
            .map(String::as_str)
            .unwrap_or("UNKNOWN DEVICE");
        let first_line = sink
            .get("node.nick")
            .map(String::as_str)
            .unwrap_or(node_name);
        if first_line == node_name {
            node_name.to_string()
        } else {
            format!("{first_line}\n{node_name}")
        }
    }

    /// Generates a display text for the combobox item at combobox index `i`
    /// (0 = Auto, 1.. = the sink at `sinks[i - 1]`).
    fn sink_display_text_for_index(
        sinks: &[std::collections::HashMap<String, String>],
        i: usize,
    ) -> String {
        if i == 0 {
            "Auto\nLet Pipewire decide".to_string()
        } else {
            sinks
                .get(i - 1)
                .map(Self::sink_display_text)
                .unwrap_or_else(|| "Invalid".to_string())
        }
    }

    /// Width for a single-line text edit: the displayed content (the text, or
    /// the hint when empty) plus [`TEXT_EDIT_EXTRA_WIDTH`], never below
    /// [`MIN_TEXT_EDIT_WIDTH`].
    fn text_edit_width(ui: &mut egui::Ui, text: &str, hint: &str) -> f32 {
        let shown = if text.is_empty() { hint } else { text };
        let content_width = Self::measure_text(ui, shown, egui::TextStyle::Body).width();
        (content_width + TEXT_EDIT_EXTRA_WIDTH).max(MIN_TEXT_EDIT_WIDTH)
    }

    /// Adds a single-line text edit sized via [`Self::text_edit_width`],
    /// using `hint` both as the placeholder and for the empty-text width.
    fn add_text_edit(ui: &mut egui::Ui, text: &mut String, hint: &str) {
        let width = Self::text_edit_width(ui, text, hint);
        ui.add(
            egui::TextEdit::singleline(text)
                .hint_text(hint)
                .desired_width(width),
        );
    }

    /// Renders a button labelled `label` that restores `default_value` into
    /// `text` when clicked. The button is disabled when the field already
    /// holds the default (compared trimmed, since Apply writes trimmed values).
    fn add_default_value_button(
        ui: &mut egui::Ui,
        text: &mut String,
        default_value: &str,
        label: &str,
    ) {
        let at_default = text.trim() == default_value;
        if ui
            .add_enabled(!at_default, egui::Button::new(label))
            .clicked()
        {
            *text = default_value.to_string();
        }
    }

    /// Measures the rendered size of `text` in the given text style, using an
    /// unbounded wrap width so the text is laid out on a single line.
    fn measure_text(ui: &mut egui::Ui, text: &str, text_style: egui::TextStyle) -> egui::Rect {
        let style = ui.style();
        let font_id = style.text_styles[&text_style].clone();
        let color = style.visuals.widgets.noninteractive.fg_stroke.color;
        let job = egui::text::LayoutJob::simple(text.to_string(), font_id, color, f32::INFINITY);
        ui.fonts_mut(|fonts| fonts.layout_job(job)).rect
    }

    /// Renders the Options tab in a scroll area with a fixed footer at the
    /// bottom holding the Apply and Cancel buttons. The footer is shown first
    /// so it keeps its space and the scroll area takes the rest.
    pub(crate) fn render_options(&mut self, ui: &mut egui::Ui) {
        // Apply is enabled only when the fields are valid and differ from Settings.
        let options_valid = self.validate_options();
        let has_changes = self.has_unapplied_changes();

        // Footer panel first so it claims its space before the scroll area.
        egui::Panel::bottom("options_footer")
            .show_separator_line(false)
            .show(ui, |ui| {
                // Center the row manually: a centered main-axis layout would
                // claim the full remaining height in a bottom panel, so measure
                // both buttons and indent the row by half the leftover width.
                let cancel_pad = ui.spacing().button_padding;
                let cancel_size = Self::measure_text(ui, "Cancel", egui::TextStyle::Body).size()
                    + 2.0 * cancel_pad;
                let apply_width =
                    Self::measure_text(ui, "\u{2714}\u{fe0f}Apply", egui::TextStyle::Heading)
                        .width()
                        + 2.0 * APPLY_BUTTON_PADDING_X;
                let row_width = cancel_size.x + apply_width + ui.spacing().item_spacing.x;
                let indent = ((ui.available_width() - row_width) * 0.5).max(0.0);

                // Some vertical margin above and below the button row.
                ui.add_space(8.0);
                // The row vertically centers its widgets on the Y axis, so
                // "Cancel" sits centered against the taller "Apply".
                ui.horizontal(|ui| {
                    if indent > 0.0 {
                        ui.add_space(indent);
                    }
                    // "Apply" sized and styled like the "Create device" button.
                    ui.spacing_mut().button_padding =
                        egui::vec2(APPLY_BUTTON_PADDING_X, APPLY_BUTTON_PADDING_Y);
                    let apply_response = ui.add_enabled(
                        options_valid && has_changes,
                        egui::Button::new(egui::RichText::new("✔️Apply").heading()),
                    );
                    // Undo the Apply padding bump so "Cancel" keeps the
                    // standard look. Cancel must work even with invalid
                    // fields, so only changes gate it.
                    ui.spacing_mut().button_padding = cancel_pad;
                    let cancel_response = ui.add_enabled(has_changes, egui::Button::new("Cancel"));

                    if apply_response.clicked() {
                        self.on_apply_options_click();
                    }
                    if cancel_response.clicked() {
                        self.on_cancel_options_click();
                    }
                });
                ui.add_space(4.0);
            });

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.render_directory_section(ui);
                ui.separator();
                self.render_device_name_section(ui);
                ui.separator();
                self.render_output_device_section(ui);
                ui.separator();
                self.render_restart_command_section(ui);
                ui.separator();
                self.render_theme_section(ui);
                self.render_dev_section(ui);
            });
    }

    /// Renders the IR files Directory section: the directory text field with
    /// the Select and Rescan buttons.
    fn render_directory_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("IR files Directory");
        ui.label("Set the directory containing IR files for surround sound:");

        ui.horizontal(|ui| {
            ui.label("Directory:");
            Self::add_text_edit(ui, &mut self.directory_text, "Path to IR files");
            if ui.button("Select").clicked() {
                // Create file dialog for directory selection
                let mut dialog = FileDialog::new().set_title("Select IR Files Directory");

                // Try to set starting directory from current directory_text;
                // `is_dir` is false for missing paths and for an empty string.
                let path = PathBuf::from(self.directory_text.trim());
                if path.is_dir() {
                    dialog = dialog.set_directory(path);
                }

                // Show directory picker dialog
                if let Some(selected_folder) = dialog.pick_folder() {
                    // Only update the text field; the directory is copied to
                    // the settings and rescanned when Apply is pressed.
                    self.directory_text = selected_folder.to_string_lossy().to_string();
                }
            }
            // Rescan re-reads the directory already applied in the settings;
            // a pending path in the text field is only applied via Apply.
            let rescan_enabled = self.settings.borrow().get_wav_directory().is_some();
            let rescan_button = ui.add_enabled(rescan_enabled, egui::Button::new("Rescan"));
            if rescan_button.clicked() {
                self.on_rescan_applied_click();
            }
        });
    }

    /// Renders the Virtual Device Name section: the name text field with the
    /// Default button.
    fn render_device_name_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("Virtual Device Name");
        ui.label("Set the name of the virtual audio device that will appear in your system audio settings:");

        ui.horizontal(|ui| {
            ui.label("Device name:");
            Self::add_text_edit(ui, &mut self.device_name_text, "Virtual device name");

            // "Default" only fills the text field, so it is disabled when the
            // field already contains the default value.
            Self::add_default_value_button(
                ui,
                &mut self.device_name_text,
                DEFAULT_VIRTUAL_DEVICE_NAME,
                "Default",
            );
        });
    }

    /// Renders the Output Device section: the sink combobox with the Reload
    /// button.
    fn render_output_device_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("Output Device");
        ui.label("Select the audio sink where the virtual surround device will output sound:");
        ui.horizontal_top(|ui| {
            ui.label("Output device:");
            // Combobox for sink selection
            let total_items = self.sinks.len() + 1; // +1 for Auto
            egui::ComboBox::from_label("")
                .selected_text(Self::sink_display_text_for_index(
                    &self.sinks,
                    self.selected_sink_index,
                ))
                .show_index(ui, &mut self.selected_sink_index, total_items, |i| {
                    Self::sink_display_text_for_index(&self.sinks, i)
                });
            // The selection is kept only in the UI state (selected_sink_index);
            // it is copied to the settings when Apply is pressed.
            // Reload button
            if ui.button("Reload").clicked() {
                self.refresh_sinks();
            }
        });
    }

    /// Renders the Service Restart Command section: the command text field
    /// with the "Use systemd" button.
    fn render_restart_command_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("Service Restart Command");
        ui.label(
            "Command used to restart the audio services when the device is created or removed:",
        );

        ui.horizontal(|ui| {
            ui.label("Command:");
            Self::add_text_edit(ui, &mut self.restart_command_text, "No command set");

            // Restore the default systemd command into the text field without
            // applying it.
            Self::add_default_value_button(
                ui,
                &mut self.restart_command_text,
                DEFAULT_SERVICE_RESTART_COMMAND,
                "Use systemd",
            );
        });
    }

    /// Renders the UI Theme section: theme buttons that are applied and
    /// persisted immediately on change, so they do not need the Apply button.
    fn render_theme_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("UI Theme");
        ui.label("Select the application visual theme:");
        let old_preference = self.theme_preference;
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.theme_preference,
                egui::ThemePreference::Light,
                "🌞 Light",
            );
            ui.selectable_value(
                &mut self.theme_preference,
                egui::ThemePreference::Dark,
                "🌙 Dark",
            );
            ui.selectable_value(
                &mut self.theme_preference,
                egui::ThemePreference::System,
                "🌟 System",
            );
        });
        if self.theme_preference != old_preference {
            // Update settings
            self.settings.borrow_mut().theme_preference = self.theme_preference;
            self.write_settings();
            // Resolve and apply immediately
            let resolved = resolve_theme(self.theme_preference);
            ui.ctx().set_theme(resolved);
        }
    }

    /// Renders the developer-only controls, shown only when dev mode is on.
    fn render_dev_section(&mut self, ui: &mut egui::Ui) {
        if !self.settings.borrow().dev_mode {
            return;
        }
        ui.separator();

        // Allow running the real restart command even in dev mode.
        // Runtime-only flag, not persisted to settings.
        let mut apply_restart = self.settings.borrow().dev_apply_restart_command;
        if ui
            .checkbox(&mut apply_restart, "Apply restart command")
            .changed()
        {
            self.settings.borrow_mut().dev_apply_restart_command = apply_restart;
        }

        if ui.button("Show modal test message").clicked() {
            self.show_modal("Test Modal", "This is a test message to demonstrate the modal dialog functionality. Click 'Continue' to close this dialog.");
        }
    }

    /// Validates the editable Options values: the directory and device name
    /// must be non-empty; an empty restart command means "never restart".
    /// The directory is checked for existence and readability only in Apply.
    fn validate_options(&self) -> bool {
        !self.directory_text.trim().is_empty() && !self.device_name_text.trim().is_empty()
    }

    /// Whether `dir_text` differs from the directory currently applied in
    /// Settings.
    fn wav_dir_changed(&self, dir_text: &str) -> bool {
        match self.settings.borrow().get_wav_directory() {
            Some(dir) => dir.to_string_lossy().as_ref() != dir_text,
            None => !dir_text.is_empty(),
        }
    }

    /// Whether the Apply-managed fields (directory, device name, restart
    /// command, output device) differ from the current Settings. Values are
    /// trimmed before comparison, since Apply trims them when writing.
    fn has_unapplied_changes(&self) -> bool {
        let settings = self.settings.borrow();

        self.wav_dir_changed(self.directory_text.trim())
            || self.selected_output_device_name() != settings.output_device
            || self.device_name_text.trim() != settings.virtual_device_name
            || self.restart_command_text.trim() != settings.service_restart_command
    }

    /// Handles the "Apply" click: bails out when the fields are invalid or
    /// the IR files directory is unusable; otherwise writes the fields to
    /// the Settings, saves once, and rescans when the directory changed.
    fn on_apply_options_click(&mut self) {
        if !self.validate_options() {
            error!("Options tab is in invalid state!");
            return;
        }

        let device_name = self.device_name_text.trim().to_string();
        let restart_command = self.restart_command_text.trim().to_string();
        let dir_text = self.directory_text.trim().to_string();
        let dir_path = PathBuf::from(&dir_text);

        // Verify the directory is usable before applying any change: a
        // single `read_dir` fails (with a descriptive error) for a missing
        // path, a non-directory, and an unreadable directory, so it covers
        // the three checks it subsumes. On failure the whole apply is cancelled.
        if let Err(e) = std::fs::read_dir(&dir_path) {
            self.show_modal(
                "Directory Unusable",
                &format!("Cannot read directory: {}", e),
            );
            return;
        }

        // Whether the directory differs from the applied one; computed before
        // the settings are overwritten below. `dir_text` is non-empty here
        // (validated above), so the helper's empty-text `None` arm matches
        // the previous unconditional `true`.
        let dir_changed = self.wav_dir_changed(&dir_text);

        // Write every collected field, then save once.
        {
            let mut settings = self.settings.borrow_mut();
            settings.virtual_device_name = device_name;
            settings.service_restart_command = restart_command;
            settings.output_device = self.selected_output_device_name();
        }

        self.write_settings();

        info!("Settings changed");

        // When the directory changed, apply it and rescan the file index.
        // safe_rescan persists the new directory crash-safely itself.
        if dir_changed {
            self.settings.borrow_mut().set_wav_directory(Some(dir_path));
            match self.safe_rescan() {
                Ok(_) => {
                    info!(
                        "Scanned IR directory: {} ({} files found)",
                        dir_text,
                        self.all_wav_index.len()
                    );
                }
                Err(e) => {
                    self.show_modal(
                        "Rescan Error",
                        &format!("Failed to rescan directory: {}", e),
                    );
                }
            }
        }
    }

    /// Handles the "Cancel" click: resets the Apply-managed UI fields back
    /// to the current Settings. The theme needs no reset (applied instantly);
    /// the sink combobox is restored by name from the saved output device.
    fn on_cancel_options_click(&mut self) {
        let settings = self.settings.borrow();

        self.directory_text = settings
            .get_wav_directory()
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        self.device_name_text = settings.virtual_device_name.clone();
        self.restart_command_text = settings.service_restart_command.clone();
        self.selected_sink_index =
            Self::find_sink_index_by_name(&self.sinks, &settings.output_device)
                .map(|idx| idx + 1) // +1 because index 0 is Auto
                .unwrap_or(0);
    }
}

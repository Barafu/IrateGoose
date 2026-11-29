mod files;
mod help_gui;
mod main_gui;
mod options_gui;
pub mod theme;

pub use main_gui::AppGUI;

/// Title used for every link to the project's GitHub repository in the UI.
pub(crate) const GITHUB_LINK_TITLE: &str = "Irate Goose Homepage";

/// URL of the project's GitHub repository.
pub(crate) const PROJECT_REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

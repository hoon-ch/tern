//! Every integration test of tern, linked into one binary: one link of
//! the crate and its dependencies instead of one per test file. nextest still
//! runs each test in a process of its own.

/// Tests that match translated output choose the language in their own
/// settings. On macOS the system language is independent of `LC_ALL`.
fn english_settings(dir: &std::path::Path) {
	std::fs::write(dir.join("settings.json"), r#"{"language":"en"}"#).expect("English settings");
}

mod checkout;
#[cfg(unix)]
mod json_script;

mod agents;
mod av_view;
mod browser;
mod bundle;
mod cli;
mod cloud;
mod cross_session;
mod daemon;
mod dock_ask;
mod draft;
mod files_delete;
mod files_open_folder;
mod files_quicklook;
mod files_width;
mod find_button;
mod git_changes;
mod git_review_cursor;
mod host_toggles;
mod language_list;
mod lightbox_phone;
mod markdown_contents;
mod math_input;
mod mission_blocks;
mod monochrome;
mod notebook_touch;
mod pane_resize;
mod park_blocks;
mod park_dodge;
mod pdf_view;
mod phone_restart;
mod pip_touch;
mod plan_doc;
mod plugin_load;
mod plugin_resize;
mod plugins;
mod push_in_front;
mod quick_chat;
mod read_dwell;
mod remote;
mod retro;
mod run_again;
mod settings_width;
mod sound_in_front;
mod stale_notifications;
mod structures;
mod surface_wait;
mod tab_faces;
mod term_links;
mod theme_marks;
mod touch_select;
mod web;
mod wrap_indent;

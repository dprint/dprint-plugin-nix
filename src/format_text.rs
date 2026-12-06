// SPDX-License-Identifier: MPL-2.0

use std::borrow::Cow;
use std::path::Path;

use dprint_core::configuration::resolve_new_line_kind;

use crate::configuration::Configuration;

/// Error that occurred while formatting Nix text.
#[derive(Debug, thiserror::Error)]
pub enum FormatError {
  /// The text could not be parsed by nixfmt-rs.
  #[error("Formatting failed: {0}")]
  Nixfmt(String),
}

pub fn format_text(_file_path: &Path, input_text: &str, config: &Configuration) -> Result<Option<String>, FormatError> {
  let new_line = resolve_new_line_kind(input_text, config.new_line_kind);
  // nixfmt-rs writes its own newlines as line feeds, but keeps the carriage
  // returns inside strings, so give it line feeds only and apply the newline
  // kind afterwards
  let normalized_text = if input_text.contains('\r') {
    Cow::Owned(input_text.replace("\r\n", "\n"))
  } else {
    Cow::Borrowed(input_text)
  };
  let formatted = nixfmt_rs::format_with(&normalized_text, &build_options(config))
    .map_err(|err| FormatError::Nixfmt(nixfmt_rs::format_error(&normalized_text, None, &err)))?;
  // compare before converting the newlines so that unchanged text isn't copied
  Ok(if input_text.split(new_line).eq(formatted.split('\n')) {
    None
  } else if new_line == "\n" {
    Some(formatted)
  } else {
    Some(formatted.replace('\n', new_line))
  })
}

fn build_options(config: &Configuration) -> nixfmt_rs::Options {
  // `Options` is non-exhaustive, so it can't be created with a struct expression
  let mut options = nixfmt_rs::Options::default();
  options.width = config.line_width as usize;
  options.indent = config.indent_width as usize;
  options
}

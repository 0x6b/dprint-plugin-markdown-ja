use dprint_core::configuration::NewLineKind;
use dprint_plugin_markdown_ja::configuration::*;
use dprint_plugin_markdown_ja::*;

#[test]
fn japanese_text_and_nested_markdown_use_the_resolved_newline() {
  let input = "日本語ABC，テスト．\n\n```md\r\n#  日本語English\r\n```\r\n";
  for (kind, newline) in [
    (NewLineKind::Auto, "\r\n"),
    (NewLineKind::LineFeed, "\n"),
    (NewLineKind::CarriageReturnLineFeed, "\r\n"),
  ] {
    let config = ConfigurationBuilder::new().new_line_kind(kind).build();
    let expected = "日本語 ABC、テスト。\n\n```md\n# 日本語 English\n```\n".replace('\n', newline);
    let result = format_text(input, &config, |_, _, _| Ok(None)).unwrap();
    assert_eq!(result.as_deref(), Some(expected.as_str()));
    assert_eq!(format_text(&expected, &config, |_, _, _| Ok(None)).unwrap(), None);
  }
}

#[test]
fn test_issue22_with_carriage_return_line_feeds() {
  let config = ConfigurationBuilder::new().build();
  let result = format_text("```\r\ntest\r\n\r\ntest\r\n```\r\n", &config, |_, _, _| Ok(None)).unwrap();
  assert_eq!(result.unwrap(), "```\ntest\n\ntest\n```\n");
}

#[test]
fn test_issue26_with_carriage_return_line_feeds() {
  let config = ConfigurationBuilder::new().build();
  let result = format_text(
    "Testing:\r\n<!-- dprint-ignore -->\r\n```json\r\ntesting\r\n```\r\n",
    &config,
    |_, _, _| Ok(None),
  )
  .unwrap();
  assert_eq!(
    result.unwrap(),
    "Testing:\n\n<!-- dprint-ignore -->\n```json\ntesting\n```\n"
  );
}

#[test]
fn test_issue35_convert_two_spaces_end_of_line_to_hard_break() {
  // In markdown, two spaces at the end of the line is a hard break.
  // To make this easier to see, we convert it to a hard break.
  let config = ConfigurationBuilder::new().build();
  let result = format_text("testing  \nasdf", &config, |_, _, _| Ok(None)).unwrap();
  assert_eq!(result.unwrap(), "testing\\\nasdf\n");
}

#[test]
fn test_issue35_ignore_two_spaces_before_hard_break() {
  let config = ConfigurationBuilder::new().build();
  let result = format_text("testing  \\\nasdf", &config, |_, _, _| Ok(None)).unwrap();
  assert_eq!(result.unwrap(), "testing\\\nasdf\n");
}

#[test]
fn test_non_breaking_spaces_with_whitespace() {
  let config = ConfigurationBuilder::new().build();
  let result = format_text("<foo>\u{a0} <foo>", &config, |_, _, _| Ok(None)).unwrap();
  assert_eq!(result.unwrap(), "<foo>\u{a0} <foo>\n");
}

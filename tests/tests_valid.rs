use anyhow::{Context, Result};
use bbcode_parser_with_validation::*;
use pest::Parser;

#[test]
fn test_valid_simple_tag() -> Result<()> {
    Grammar::parse(Rule::tag, "[b]Hello[/b]").context("Simple tag should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_tag_with_attribute() -> Result<()> {
    Grammar::parse(Rule::tag, "[url=https://example.com]Link[/url]")
        .context("Tag with attribute should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_empty_tag() -> Result<()> {
    Grammar::parse(Rule::tag, "[br][/br]").context("Empty tag should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_nested_tags() -> Result<()> {
    Grammar::parse(Rule::tag, "[b][i]text[/i][/b]")
        .context("Nested tags should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_multiple_tags_in_content() -> Result<()> {
    Grammar::parse(Rule::content, "[b]bold[/b] and [i]italic[/i]")
        .context("Multiple tags in content should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_document_with_text_and_tags() -> Result<()> {
    Grammar::parse(Rule::document, "Hello [b]bold[/b] world")
        .context("Document with mixed text and tags should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_document_with_only_text() -> Result<()> {
    Grammar::parse(Rule::document, "Just plain text")
        .context("Document with only text should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_text_without_tags() -> Result<()> {
    Grammar::parse(Rule::text, "Just plain text")
        .context("Plain text should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_attribute_with_special_chars() -> Result<()> {
    Grammar::parse(Rule::tag, "[color=#FF0000]Red[/color]")
        .context("Attribute with special chars should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_single_named_attribute() -> Result<()> {
    Grammar::parse(Rule::tag, "[img width=100]image.jpg[/img]")
        .context("Tag with single named attribute should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_multiple_named_attributes() -> Result<()> {
    Grammar::parse(Rule::tag, "[img width=100 height=200]image.jpg[/img]")
        .context("Tag with multiple named attributes should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_named_attr_single() -> Result<()> {
    Grammar::parse(Rule::named_attr, " width=100")
        .context("Single named attribute should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_named_attrs_multiple() -> Result<()> {
    Grammar::parse(Rule::named_attrs, " width=100 height=200")
        .context("Multiple named attributes should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_attr_name() -> Result<()> {
    Grammar::parse(Rule::attr_name, "width").context("Attribute name should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_attributes_simple() -> Result<()> {
    Grammar::parse(Rule::attributes, "=value")
        .context("Simple attributes should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_attributes_named() -> Result<()> {
    Grammar::parse(Rule::attributes, " width=100 height=200")
        .context("Named attributes should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_nested_tags_with_named_attributes() -> Result<()> {
    Grammar::parse(
        Rule::tag,
        "[div class=container][img width=100 height=200]pic.jpg[/img][/div]",
    )
    .context("Nested tags with named attributes should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_self_closing_br() -> Result<()> {
    Grammar::parse(Rule::tag, "[br]").context("Self-closing br tag should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_self_closing_hr() -> Result<()> {
    Grammar::parse(Rule::tag, "[hr]").context("Self-closing hr tag should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_self_closing_asterisk() -> Result<()> {
    Grammar::parse(Rule::tag, "[*]")
        .context("Self-closing asterisk tag should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_content_with_self_closing() -> Result<()> {
    Grammar::parse(Rule::content, "Line 1[br]Line 2[br]Line 3")
        .context("Content with self-closing tags should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_mixed_paired_and_self_closing() -> Result<()> {
    Grammar::parse(Rule::content, "[b]Bold[/b][br][i]Italic[/i]")
        .context("Mixed paired and self-closing tags should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_list_with_asterisks() -> Result<()> {
    Grammar::parse(Rule::tag, "[list][*]Item 1[*]Item 2[*]Item 3[/list]")
        .context("List with asterisk tags should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_self_closing_tag_rule() -> Result<()> {
    Grammar::parse(Rule::self_closing_tag, "[br]")
        .context("Self-closing tag rule should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_paired_tag_rule() -> Result<()> {
    Grammar::parse(Rule::paired_tag, "[b]text[/b]")
        .context("Paired tag rule should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_document_with_self_closing() -> Result<()> {
    Grammar::parse(Rule::document, "Paragraph 1[br][br]Paragraph 2[hr]End")
        .context("Document with self-closing tags should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_named_attributes_with_underscores() -> Result<()> {
    Grammar::parse(Rule::tag, "[link max_width=500]Link[/link]")
        .context("Named attribute with underscores should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_named_attributes_mixed_whitespace() -> Result<()> {
    Grammar::parse(Rule::tag, "[img\twidth=100  \n height=200]image.jpg[/img]")
        .context("Named attributes with mixed whitespace should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_nested_structure() -> Result<()> {
    Grammar::parse(Rule::tag, "[a][b][c]text[/c][/b][/a]")
        .context("Nested structure should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_simple_attr() -> Result<()> {
    Grammar::parse(Rule::simple_attr, "=value")
        .context("Simple attribute should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_simple_attr_with_url() -> Result<()> {
    Grammar::parse(Rule::simple_attr, "=https://example.com")
        .context("Simple attribute with URL should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_attr_value_alphanumeric() -> Result<()> {
    Grammar::parse(Rule::attr_value, "value123")
        .context("Alphanumeric attribute value should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_attr_value_with_special_chars() -> Result<()> {
    Grammar::parse(Rule::attr_value, "https://example.com/path?query=value")
        .context("Attribute value with special chars should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_content_empty() -> Result<()> {
    Grammar::parse(Rule::content, "").context("Empty content should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_content_mixed() -> Result<()> {
    Grammar::parse(Rule::content, "Text before [b]bold[/b] text after")
        .context("Content with mixed text and tags should parse successfully")?;
    Ok(())
}

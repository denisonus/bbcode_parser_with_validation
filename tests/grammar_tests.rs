use anyhow::{Context, Result};
use bbcode_parser_with_validation::*;
use pest::Parser;

// Valid syntax tests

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
fn test_valid_document_with_only_tags() -> Result<()> {
    Grammar::parse(Rule::document, "[b]Hello[/b]")
        .context("Document with only tags should parse successfully")?;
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
fn test_valid_nested_structure() -> Result<()> {
    Grammar::parse(Rule::tag, "[a][b][c]text[/c][/b][/a]")
        .context("Nested structure should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_attr_simple() -> Result<()> {
    Grammar::parse(Rule::attr, "=value").context("Simple attribute should parse successfully")?;
    Ok(())
}

#[test]
fn test_valid_attr_with_url() -> Result<()> {
    Grammar::parse(Rule::attr, "=https://example.com")
        .context("Attribute with URL should parse successfully")?;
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

// Invalid syntax tests

#[test]
fn test_invalid_unclosed_tag() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[b]text");
    anyhow::ensure!(result.is_err(), "Unclosed tag should fail");
    Ok(())
}

#[test]
fn test_invalid_missing_opening_tag() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "text[/b]");
    anyhow::ensure!(result.is_err(), "Missing opening tag should fail");
    Ok(())
}

#[test]
fn test_invalid_tag_name_with_numbers() -> Result<()> {
    let result = Grammar::parse(Rule::tag_name, "123");
    anyhow::ensure!(result.is_err(), "Tag name with only numbers should fail");
    Ok(())
}

#[test]
fn test_invalid_tag_name_with_special_chars() -> Result<()> {
    let result = Grammar::parse(Rule::tag_name, "-");
    anyhow::ensure!(
        result.is_err(),
        "Tag name with only special chars should fail"
    );
    Ok(())
}

#[test]
fn test_invalid_full_tag_with_numbers_in_name() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[tag123]text[/tag123]");
    anyhow::ensure!(
        result.is_err(),
        "Full tag with numbers in tag name should fail"
    );
    Ok(())
}

#[test]
fn test_invalid_full_tag_with_special_chars_in_name() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[tag-name]text[/tag-name]");
    anyhow::ensure!(
        result.is_err(),
        "Full tag with special chars in tag name should fail"
    );
    Ok(())
}

#[test]
fn test_invalid_empty_tag_name() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[]text[/]");
    anyhow::ensure!(result.is_err(), "Empty tag name should fail");
    Ok(())
}

#[test]
fn test_invalid_attribute_with_brackets() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[url=[test]]Link[/url]");
    anyhow::ensure!(result.is_err(), "Attribute with brackets should fail");
    Ok(())
}

#[test]
fn test_invalid_space_in_opening_tag() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[ b]text[/b]");
    anyhow::ensure!(result.is_err(), "Space in opening tag should fail");
    Ok(())
}

#[test]
fn test_invalid_attr_without_equals() -> Result<()> {
    let result = Grammar::parse(Rule::attr, "value");
    anyhow::ensure!(result.is_err(), "Attribute without '=' should fail");
    Ok(())
}

#[test]
fn test_invalid_attr_value_starts_with_bracket() -> Result<()> {
    let result = Grammar::parse(Rule::attr_value, "[value");
    anyhow::ensure!(
        result.is_err(),
        "Attribute value starting with '[' should fail"
    );
    Ok(())
}

// Matching tags validation

#[test]
fn test_matching_tags_simple() -> Result<()> {
    let pair = Grammar::parse(Rule::tag, "[b]text[/b]")
        .context("Failed to parse tag")?
        .next()
        .context("No pairs found")?;
    validate_matching_tags(&pair).context("Tags should match")?;
    Ok(())
}

#[test]
fn test_matching_tags_with_attribute() -> Result<()> {
    let pair = Grammar::parse(Rule::tag, "[url=test.com]link[/url]")
        .context("Failed to parse tag")?
        .next()
        .context("No pairs found")?;
    validate_matching_tags(&pair).context("Tags with attribute should match")?;
    Ok(())
}

#[test]
fn test_matching_tags_nested() -> Result<()> {
    let pair = Grammar::parse(Rule::tag, "[b][i]text[/i][/b]")
        .context("Failed to parse tag")?
        .next()
        .context("No pairs found")?;
    validate_matching_tags(&pair).context("Nested matching tags should validate")?;
    Ok(())
}

#[test]
fn test_matching_tags_deeply_nested() -> Result<()> {
    let pair = Grammar::parse(Rule::tag, "[a][b][c]text[/c][/b][/a]")
        .context("Failed to parse tag")?
        .next()
        .context("No pairs found")?;
    validate_matching_tags(&pair).context("Deeply nested matching tags should validate")?;
    Ok(())
}

#[test]
fn test_matching_tags_multiple_in_content() -> Result<()> {
    let pair = Grammar::parse(Rule::tag, "[div][b]bold[/b] and [i]italic[/i][/div]")
        .context("Failed to parse tag")?
        .next()
        .context("No pairs found")?;
    validate_matching_tags(&pair).context("Multiple nested tags should all match")?;
    Ok(())
}

// Mismatched tags validation

#[test]
fn test_mismatched_tags_simple() -> Result<()> {
    let pair = Grammar::parse(Rule::tag, "[b]text[/i]")
        .context("Failed to parse tag")?
        .next()
        .context("No pairs found")?;
    let validation = validate_matching_tags(&pair);
    anyhow::ensure!(
        validation.is_err(),
        "Mismatched tags 'b' and 'i' should fail validation"
    );
    Ok(())
}

#[test]
fn test_mismatched_tags_case_sensitive() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[b]text[/B]");

    if result.is_ok() {
        let pair = result.unwrap().next().context("No pairs found")?;
        let validation = validate_matching_tags(&pair);
        anyhow::ensure!(
            validation.is_err(),
            "Case-sensitive tags 'b' and 'B' should fail validation"
        );
    }
    Ok(())
}

#[test]
fn test_mismatched_nested_tags() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[b][i]text[/b][/i]");

    if result.is_ok() {
        let pair = result.unwrap().next().context("No pairs found")?;
        let validation = validate_matching_tags(&pair);
        anyhow::ensure!(
            validation.is_err(),
            "Incorrectly nested tags should fail validation"
        );
    }
    Ok(())
}

#[test]
fn test_mismatched_with_attribute() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[url=test.com]link[/link]");

    if result.is_ok() {
        let pair = result.unwrap().next().context("No pairs found")?;
        let validation = validate_matching_tags(&pair);
        anyhow::ensure!(
            validation.is_err(),
            "Mismatched 'url' and 'link' should fail validation"
        );
    }
    Ok(())
}

use anyhow::Result;
use bbcode_parser_with_validation::*;
use pest::Parser;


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
fn test_invalid_simple_attr_without_equals() -> Result<()> {
    let result = Grammar::parse(Rule::simple_attr, "value");
    anyhow::ensure!(result.is_err(), "Simple attribute without '=' should fail");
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

#[test]
fn test_invalid_named_attr_without_equals() -> Result<()> {
    let result = Grammar::parse(Rule::named_attr, " width100");
    anyhow::ensure!(result.is_err(), "Named attribute without '=' should fail");
    Ok(())
}

#[test]
fn test_invalid_named_attr_without_value() -> Result<()> {
    let result = Grammar::parse(Rule::named_attr, " width=");
    anyhow::ensure!(result.is_err(), "Named attribute without value should fail");
    Ok(())
}

#[test]
fn test_invalid_named_attr_without_name() -> Result<()> {
    let result = Grammar::parse(Rule::named_attr, " =100");
    anyhow::ensure!(result.is_err(), "Named attribute without name should fail");
    Ok(())
}

#[test]
fn test_invalid_named_attr_no_leading_space() -> Result<()> {
    let result = Grammar::parse(Rule::named_attr, "width=100");
    anyhow::ensure!(
        result.is_err(),
        "Named attribute without leading whitespace should fail"
    );
    Ok(())
}

#[test]
fn test_invalid_attr_name_with_numbers_at_start() -> Result<()> {
    let result = Grammar::parse(Rule::attr_name, "1width");
    anyhow::ensure!(
        result.is_err(),
        "Attribute name starting with numbers should fail"
    );
    Ok(())
}

#[test]
fn test_invalid_attr_name_with_hyphen_in_tag() -> Result<()> {
    let result = Grammar::parse(Rule::named_attr, " width-height=100");
    anyhow::ensure!(
        result.is_err(),
        "Named attribute with hyphen in name should fail"
    );
    Ok(())
}

#[test]
fn test_invalid_attr_value_with_spaces_in_tag() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[img alt=hello world]pic.jpg[/img]");
    anyhow::ensure!(
        result.is_err(),
        "Tag with attribute value containing spaces should fail"
    );
    Ok(())
}

#[test]
fn test_invalid_mixed_simple_and_named_attributes() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[url=https://example.com width=100]Link[/url]");
    anyhow::ensure!(
        result.is_err(),
        "Mixing simple and named attributes should fail"
    );
    Ok(())
}

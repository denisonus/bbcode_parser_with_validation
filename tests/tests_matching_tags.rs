use anyhow::{Context, Result};
use bbcode_parser_with_validation::*;
use pest::Parser;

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
fn test_matching_tags_multiple_in_content() -> Result<()> {
    let pair = Grammar::parse(Rule::tag, "[div][b]bold[/b] and [i]italic[/i][/div]")
        .context("Failed to parse tag")?
        .next()
        .context("No pairs found")?;
    validate_matching_tags(&pair).context("Multiple nested tags should all match")?;
    Ok(())
}

#[test]
fn test_matching_tags_with_single_named_attribute() -> Result<()> {
    let pair = Grammar::parse(Rule::tag, "[img width=100]image.jpg[/img]")
        .context("Failed to parse tag")?
        .next()
        .context("No pairs found")?;
    validate_matching_tags(&pair).context("Tags with single named attribute should match")?;
    Ok(())
}

#[test]
fn test_matching_tags_with_multiple_named_attributes() -> Result<()> {
    let pair = Grammar::parse(Rule::tag, "[img width=100 height=200]image.jpg[/img]")
        .context("Failed to parse tag")?
        .next()
        .context("No pairs found")?;
    validate_matching_tags(&pair).context("Tags with multiple named attributes should match")?;
    Ok(())
}

#[test]
fn test_matching_nested_tags_with_named_attributes() -> Result<()> {
    let pair = Grammar::parse(
        Rule::tag,
        "[div class=container][img width=100]pic.jpg[/img][/div]",
    )
    .context("Failed to parse tag")?
    .next()
    .context("No pairs found")?;
    validate_matching_tags(&pair).context("Nested tags with named attributes should all match")?;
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

#[test]
fn test_mismatched_with_named_attributes() -> Result<()> {
    let result = Grammar::parse(Rule::tag, "[img width=100 height=200]pic.jpg[/picture]");

    if result.is_ok() {
        let pair = result.unwrap().next().context("No pairs found")?;
        let validation = validate_matching_tags(&pair);
        anyhow::ensure!(
            validation.is_err(),
            "Mismatched 'img' and 'picture' with named attributes should fail validation"
        );
    }
    Ok(())
}

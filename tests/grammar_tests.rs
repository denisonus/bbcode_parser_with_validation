use bbcode_parser_with_validation::*;
use pest::Parser;

// Valid syntax tests

#[test]
fn test_valid_simple_tag() {
    let result = Grammar::parse(Rule::tag, "[b]Hello[/b]");
    assert!(result.is_ok(), "Simple tag should parse successfully");
}

#[test]
fn test_valid_tag_with_attribute() {
    let result = Grammar::parse(Rule::tag, "[url=https://example.com]Link[/url]");
    assert!(
        result.is_ok(),
        "Tag with attribute should parse successfully"
    );
}

#[test]
fn test_valid_empty_tag() {
    let result = Grammar::parse(Rule::tag, "[br][/br]");
    assert!(result.is_ok(), "Empty tag should parse successfully");
}

#[test]
fn test_valid_nested_tags() {
    let result = Grammar::parse(Rule::tag, "[b][i]text[/i][/b]");
    assert!(result.is_ok(), "Nested tags should parse successfully");
}

#[test]
fn test_valid_multiple_tags_in_content() {
    let result = Grammar::parse(Rule::content, "[b]bold[/b] and [i]italic[/i]");
    assert!(
        result.is_ok(),
        "Multiple tags in content should parse successfully"
    );
}

#[test]
fn test_valid_document_with_text_and_tags() {
    let result = Grammar::parse(Rule::document, "Hello [b]bold[/b] world");
    assert!(
        result.is_ok(),
        "Document with mixed text and tags should parse successfully"
    );
}

#[test]
fn test_valid_document_with_only_text() {
    let result = Grammar::parse(Rule::document, "Just plain text");
    assert!(
        result.is_ok(),
        "Document with only text should parse successfully"
    );
}

#[test]
fn test_valid_document_with_only_tags() {
    let result = Grammar::parse(Rule::document, "[b]Hello[/b]");
    assert!(
        result.is_ok(),
        "Document with only tags should parse successfully"
    );
}

#[test]
fn test_valid_text_without_tags() {
    let result = Grammar::parse(Rule::text, "Just plain text");
    assert!(result.is_ok(), "Plain text should parse successfully");
}

#[test]
fn test_valid_attribute_with_special_chars() {
    let result = Grammar::parse(Rule::tag, "[color=#FF0000]Red[/color]");
    assert!(
        result.is_ok(),
        "Attribute with special chars should parse successfully"
    );
}

#[test]
fn test_valid_nested_structure() {
    let result = Grammar::parse(Rule::tag, "[a][b][c]text[/c][/b][/a]");
    assert!(result.is_ok(), "Nested structure should parse successfully");
}

#[test]
fn test_valid_attr_simple() {
    let result = Grammar::parse(Rule::attr, "=value");
    assert!(result.is_ok(), "Simple attribute should parse successfully");
}

#[test]
fn test_valid_attr_with_url() {
    let result = Grammar::parse(Rule::attr, "=https://example.com");
    assert!(
        result.is_ok(),
        "Attribute with URL should parse successfully"
    );
}

#[test]
fn test_valid_attr_value_alphanumeric() {
    let result = Grammar::parse(Rule::attr_value, "value123");
    assert!(
        result.is_ok(),
        "Alphanumeric attribute value should parse successfully"
    );
}

#[test]
fn test_valid_attr_value_with_special_chars() {
    let result = Grammar::parse(Rule::attr_value, "https://example.com/path?query=value");
    assert!(
        result.is_ok(),
        "Attribute value with special chars should parse successfully"
    );
}

#[test]
fn test_valid_content_empty() {
    let result = Grammar::parse(Rule::content, "");
    assert!(result.is_ok(), "Empty content should parse successfully");
}

#[test]
fn test_valid_content_mixed() {
    let result = Grammar::parse(Rule::content, "Text before [b]bold[/b] text after");
    assert!(
        result.is_ok(),
        "Content with mixed text and tags should parse successfully"
    );
}

// Invalid syntax tests

#[test]
fn test_invalid_unclosed_tag() {
    let result = Grammar::parse(Rule::tag, "[b]text");
    assert!(result.is_err(), "Unclosed tag should fail");
}

#[test]
fn test_invalid_missing_opening_tag() {
    let result = Grammar::parse(Rule::tag, "text[/b]");
    assert!(result.is_err(), "Missing opening tag should fail");
}

#[test]
fn test_invalid_tag_name_with_numbers() {
    let result = Grammar::parse(Rule::tag_name, "123");
    assert!(result.is_err(), "Tag name with only numbers should fail");
}

#[test]
fn test_invalid_tag_name_with_special_chars() {
    let result = Grammar::parse(Rule::tag_name, "-");
    assert!(
        result.is_err(),
        "Tag name with only special chars should fail"
    );
}

#[test]
fn test_invalid_full_tag_with_numbers_in_name() {
    let result = Grammar::parse(Rule::tag, "[tag123]text[/tag123]");
    assert!(
        result.is_err(),
        "Full tag with numbers in tag name should fail"
    );
}

#[test]
fn test_invalid_full_tag_with_special_chars_in_name() {
    let result = Grammar::parse(Rule::tag, "[tag-name]text[/tag-name]");
    assert!(
        result.is_err(),
        "Full tag with special chars in tag name should fail"
    );
}

#[test]
fn test_invalid_empty_tag_name() {
    let result = Grammar::parse(Rule::tag, "[]text[/]");
    assert!(result.is_err(), "Empty tag name should fail");
}

#[test]
fn test_invalid_attribute_with_brackets() {
    let result = Grammar::parse(Rule::tag, "[url=[test]]Link[/url]");
    assert!(result.is_err(), "Attribute with brackets should fail");
}

#[test]
fn test_invalid_space_in_opening_tag() {
    let result = Grammar::parse(Rule::tag, "[ b]text[/b]");
    assert!(result.is_err(), "Space in opening tag should fail ");
}

#[test]
fn test_invalid_attr_without_equals() {
    let result = Grammar::parse(Rule::attr, "value");
    assert!(result.is_err(), "Attribute without '=' should fail");
}

#[test]
fn test_invalid_attr_value_starts_with_bracket() {
    let result = Grammar::parse(Rule::attr_value, "[value");
    assert!(
        result.is_err(),
        "Attribute value starting with '[' should fail"
    );
}

// Matching tags validation

#[test]
fn test_matching_tags_simple() {
    let result = Grammar::parse(Rule::tag, "[b]text[/b]");
    assert!(result.is_ok());
    let pair = result.unwrap().next().unwrap();
    assert!(validate_matching_tags(&pair).is_ok(), "Tags should match");
}

#[test]
fn test_matching_tags_with_attribute() {
    let result = Grammar::parse(Rule::tag, "[url=test.com]link[/url]");
    assert!(result.is_ok());
    let pair = result.unwrap().next().unwrap();
    assert!(
        validate_matching_tags(&pair).is_ok(),
        "Tags with attribute should match"
    );
}

#[test]
fn test_matching_tags_nested() {
    let result = Grammar::parse(Rule::tag, "[b][i]text[/i][/b]");
    assert!(result.is_ok());
    let pair = result.unwrap().next().unwrap();
    assert!(
        validate_matching_tags(&pair).is_ok(),
        "Nested matching tags should validate"
    );
}

#[test]
fn test_matching_tags_deeply_nested() {
    let result = Grammar::parse(Rule::tag, "[a][b][c]text[/c][/b][/a]");
    assert!(result.is_ok());
    let pair = result.unwrap().next().unwrap();
    assert!(
        validate_matching_tags(&pair).is_ok(),
        "Deeply nested matching tags should validate"
    );
}

#[test]
fn test_matching_tags_multiple_in_content() {
    let result = Grammar::parse(Rule::tag, "[div][b]bold[/b] and [i]italic[/i][/div]");
    assert!(result.is_ok());
    let pair = result.unwrap().next().unwrap();
    assert!(
        validate_matching_tags(&pair).is_ok(),
        "Multiple nested tags should all match"
    );
}

// Mismatched tags validation

#[test]
fn test_mismatched_tags_simple() {
    let pair = Grammar::parse(Rule::tag, "[b]text[/i]")
        .unwrap()
        .next()
        .unwrap();
    let validation = validate_matching_tags(&pair);
    assert!(
        validation.is_err(),
        "Mismatched tags 'b' and 'i' should fail validation"
    );
}

#[test]
fn test_mismatched_tags_case_sensitive() {
    let result = Grammar::parse(Rule::tag, "[b]text[/B]");

    if result.is_ok() {
        let pair = result.unwrap().next().unwrap();
        let validation = validate_matching_tags(&pair);
        assert!(
            validation.is_err(),
            "Case-sensitive tags 'b' and 'B' should fail validation"
        );
    }
}

#[test]
fn test_mismatched_nested_tags() {
    let result = Grammar::parse(Rule::tag, "[b][i]text[/b][/i]");

    if result.is_ok() {
        let pair = result.unwrap().next().unwrap();
        let validation = validate_matching_tags(&pair);
        assert!(
            validation.is_err(),
            "Incorrectly nested tags should fail validation"
        );
    }
}

#[test]
fn test_mismatched_with_attribute() {
    let result = Grammar::parse(Rule::tag, "[url=test.com]link[/link]");

    if result.is_ok() {
        let pair = result.unwrap().next().unwrap();
        let validation = validate_matching_tags(&pair);
        assert!(
            validation.is_err(),
            "Mismatched 'url' and 'link' should fail validation"
        );
    }
}

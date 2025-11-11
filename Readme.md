# BBCode Parser with Validation

A basic BBCode parser with tag validation

## Description

Parses BBCode markup language (used in forums and CMS) with validation ensuring all opening and closing tags are properly matched and nested.

## Supported BBCode Tags

### Tag Types

**Supported:**
- **Simple tags**: `[b]bold[/b]`, `[i]italic[/i]`, `[u]underline[/u]`, etc.
- **Tags with attributes**: `[url=https://example.com]link[/url]`, `[color=#FF0000]red text[/color]`
- **Nested tags**: `[b][i]bold italic[/i][/b]`

**Not Supported:**
- **Named attributes**: `[style color=#FF00FF]Text[/style]` - not supported, only `[tagname=value]` format works

## Usage

### Running the CLI

* Parse a BBCode file
    ```bash
    bbcode-parser parse <path_to_file>
    ```

* Parse with parse tree output
    ```bash
    bbcode-parser parse <path_to_file> --tree
    ```

* Show help information
    ```bash
    bbcode-parser help
    ```

* Show credits and license
    ```bash
    bbcode-parser credits
    ```

## How the Parsing Works

The parsing process uses the **Pest** parsing library with a custom PEG (Parsing Expression Grammar) defined in `grammar.pest`. The parser starts with syntax parsing to build a syntax tree and then uses validation function:

### Phase 1: Syntax Parsing

The PEG grammar defines rules for valid BBCode structure:
- **Document**: Root rule ensuring complete input is parsed (SOI to EOI)
- **Tags**: Matches `[tagname]content[/tagname]` or `[tagname=value]content[/tagname]`
- **Tag names**: ASCII alphabetic characters only (a-z, A-Z)
- **Attributes**: Optional values after `=` (e.g., `[url=example.com]`)
- **Content**: Can contain nested tags or plain text
- **Text**: Any characters that don't start with `[`

The parser builds an Abstract Syntax Tree (AST) from the input according to these rules.

### Phase 2: Validation

The `validate_matching_tags()` function recursively traverses the AST to ensure:
- Every opening tag has a matching closing tag
- Tag names match exactly (case-sensitive)
- Proper nesting (no overlapping tags)
- Complete structure (no missing content or tags)

Errors are reported with specific types: `MissingOpeningTag`, `MissingClosingTag`, `TagMismatch`, etc.

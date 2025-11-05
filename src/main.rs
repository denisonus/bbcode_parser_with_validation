use pest::Parser;
use bbcode_parser_with_validation::*;

fn main() {
    let input = "Hello world [b]bold text[/b] and more";
    
    println!("Parsing: {}", input);
    
    match Grammar::parse(Rule::document, input) {
        Ok(mut pairs) => {
            if let Some(pair) = pairs.next() {
                match validate_matching_tags(&pair) {
                    Ok(_) => {
                        println!("Valid BBCode");
                        println!("\nParse tree:\n{:#?}", pair);
                    }
                    Err(e) => {
                        println!("Validation error: {}", e);
                    }
                }
            }
        }
        Err(e) => {
            println!("Parse error: {}", e);
        }
    }
}


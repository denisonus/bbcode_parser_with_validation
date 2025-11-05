use pest_derive::Parser;
use pest::iterators::Pair;
use thiserror::Error;

#[derive(Parser)]
#[grammar = "./grammar.pest"]
pub struct Grammar;

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Missing opening tag")]
    MissingOpeningTag,
    
    #[error("Missing content")]
    MissingContent,
    
    #[error("Missing content after attribute")]
    MissingContentAfterAttribute,
    
    #[error("Missing closing tag")]
    MissingClosingTag,
    
    #[error("Tag mismatch: opening tag '[{opening}]' does not match closing tag '[/{closing}]'")]
    TagMismatch { opening: String, closing: String },
}

pub fn validate_matching_tags(pair: &Pair<Rule>) -> Result<(), ValidationError> {
    match pair.as_rule() {
        Rule::document => {
            for inner_pair in pair.clone().into_inner() {
                if inner_pair.as_rule() == Rule::content {
                    validate_matching_tags(&inner_pair)?;
                }
            }
            Ok(())
        }
        Rule::tag => {
            let mut inner = pair.clone().into_inner();
            
            let opening_tag = inner.next()
                .ok_or(ValidationError::MissingOpeningTag)?;
            let opening_name = opening_tag.as_str();
            
            // Skip attribute if present
            let mut next = inner.next()
                .ok_or(ValidationError::MissingContent)?;
            if next.as_rule() == Rule::attr {
                next = inner.next()
                    .ok_or(ValidationError::MissingContentAfterAttribute)?;
            }
            
            // Validate recursively
            if next.as_rule() == Rule::content {
                validate_matching_tags(&next)?;
            }
            
            let closing_tag = inner.next()
                .ok_or(ValidationError::MissingClosingTag)?;
            let closing_name = closing_tag.as_str();
            
            if opening_name != closing_name {
                return Err(ValidationError::TagMismatch {
                    opening: opening_name.to_string(),
                    closing: closing_name.to_string(),
                });
            }
            
            Ok(())
        }
        Rule::content => {
            for inner_pair in pair.clone().into_inner() {
                if inner_pair.as_rule() == Rule::tag {
                    validate_matching_tags(&inner_pair)?;
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
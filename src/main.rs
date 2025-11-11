use bbcode_parser_with_validation::*;
use clap::{Parser, Subcommand};
use pest::Parser as PestParser;
use std::fs;
use std::process;

#[derive(Parser)]
#[command(name = "bbcode-parser")]
#[command(bin_name = "bbcode-parser")]
#[command(version = "0.1.0")]
#[command(about = "A BBCode parser with validation")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Parse a BBCode file and validate tags
    Parse {
        /// Path to the BBCode file to parse
        #[arg(value_name = "FILE")]
        file: String,

        /// Show the parse tree
        #[arg(short, long)]
        tree: bool,
    },
    /// Display credits and license information
    Credits,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Parse { file, tree } => {
            parse_file(&file, tree);
        }
        Commands::Credits => {
            display_credits();
        }
    }
}

fn parse_file(file_path: &str, show_tree: bool) {
    let input = match fs::read_to_string(file_path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", file_path, e);
            process::exit(1);
        }
    };

    println!("Parsing file: {}", file_path);

    match Grammar::parse(Rule::document, &input) {
        Ok(mut pairs) => {
            if let Some(pair) = pairs.next() {
                match validate_matching_tags(&pair) {
                    Ok(_) => {
                        println!("Valid BBCode - All tags are properly matched and nested");
                        if show_tree {
                            println!("\nParse tree:");
                            println!("{:#?}", pair);
                        }
                    }
                    Err(e) => {
                        eprintln!("Validation error: {}", e);
                        process::exit(1);
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Parse error: {}", e);
            process::exit(1);
        }
    }
}

fn display_credits() {
    println!("BBCode Parser with Validation");
    println!();
    println!("Version: 0.1.0");
    println!("Author:  Denys Solomennyi");
    println!("License: MIT");
    println!();
    println!("DESCRIPTION:");
    println!("    A BBCode parser that validates proper tag matching and nesting.");
    println!("    Built with the Pest parsing library.");
    println!();
    println!("DEPENDENCIES:");
    println!("    pest - PEG parser generator");
    println!("    pest_derive - Pest derive macros");
    println!("    thiserror - Error handling");
    println!("    anyhow - Error handling in tests");
    println!("    clap - Command line argument parser");
    println!();
    println!("Repository: https://github.com/denisonus/bbcode_parser_with_validation");
}

use std::{env, process};

use md_to_html::{convert_to_html, extract_md_content, save};

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|e| {
        println!("Error building configs: {e}");
        process::exit(1);
    });

    Config::run(&config);
}

// TODO: Support custom output path
struct Config {
    md_file: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("Too few args. Specify the target MD file.");
        }

        // TODO: Ensure target file is of markdown type

        Ok(Config {
            md_file: args[1].clone(),
        })
    }

    fn run(config: &Config) {
        let content = extract_md_content(&config.md_file);
        match content {
            Ok(content) => match convert_to_html(&content) {
                Ok(html) => {
                    let _ = save(&html, &config.md_file);
                }
                Err(e) => {
                    println!("Error converting Markdown to HTML: {}", e.to_string());
                    process::exit(1);
                }
            },
            Err(e) => {
                println!("Error: {e}");
                process::exit(1);
            }
        }
    }
}

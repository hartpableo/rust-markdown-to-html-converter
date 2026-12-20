use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|e| {
        println!("Error building configs: {e}");
        process::exit(1);
    });

    let content = extract_md_content(&config.md_file);
    match content {
        Ok(content) => {
            println!("{content}");
        },
        Err(e) => {
            println!("Error: {e}");
            process::exit(1);
        }
    }
}

// TODO: Support custom output path
struct Config {
    md_file: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("Too few args");
        }

        Ok(Config {
            md_file: args[1].clone(),
        })
    }
}

fn extract_md_content(file: &str) -> Result<String, String> {
    fs::read_to_string(file).map_err(|err| err.to_string())
}

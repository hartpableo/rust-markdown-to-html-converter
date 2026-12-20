use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|e| {
        println!("Error building configs: {e}");
        process::exit(1);
    });

    println!("{}", &config.md_file);
}

// TODO: Support custom output path
struct Config {
    md_file: String
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("Too few args")
        }

        Ok(Config {
            md_file: args[1].clone()   
        })
    }
}

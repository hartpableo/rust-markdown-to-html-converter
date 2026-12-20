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
            match convert_to_html(&content) {
                Ok(html) => {
                    let _ = save(&html);
                },
                Err(e) => {
                    println!("Error converting Markdown to HTML: {}", e.to_string());
                    process::exit(1);
                }
            }
        }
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
            return Err("Too few args. Specify the target MD file.");
        }

        // TODO: Ensure target file is of markdown type

        Ok(Config {
            md_file: args[1].clone(),
        })
    }
}

fn extract_md_content(file: &str) -> Result<String, String> {
    fs::read_to_string(file).map_err(|err| err.to_string())
}

fn convert_to_html(content: &String) -> Result<String, String> {
let mut html = String::from(r#"
<!doctype html>
<html lang="en" dir="ltr">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0, minimum-scale=1.0">
  <meta http-equiv="X-UA-Compatible" content="ie=edge">
  <title></title>
  <style>
        body {font-family: sans-serif; max-width: 900px; margin-inline: auto;}
  </style>
</head>
"#,
    ); // TODO: Get the title from the H1

    for line in content.lines() {
        // Headings
        if line.starts_with("#") {
            let splitted: Vec<&str> = line.split(" ").collect();
            let heading_level = &splitted[0].len();
            html.push_str(&format!(
                "<h{}>{}</h{}>",
                heading_level,
                &line[heading_level + 1..],
                heading_level
            ));
        }
        // Generic fallback: Just save raw line to the HTML
        else {
            html.push_str(line);
        }
    }

    html.push_str("</body></html>");

    Ok(html)
}

fn save(html: &String) -> Result<(), String> {
    let mut path = env::current_dir().map_err(|e| e.to_string())?;
    path.push("output");
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    path.push("index.html"); // TODO: Make the filename more dynamic based on the HTML content

    fs::write(&path, html).map_err(|e| e.to_string())?;

    println!("Saved to: {}", path.display());

    Ok(())
}

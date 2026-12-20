use std::{env, fs};

pub fn extract_md_content(file: &str) -> Result<String, String> {
    fs::read_to_string(file).map_err(|err| err.to_string())
}

pub fn convert_to_html(content: &String) -> Result<String, String> {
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
            html.push_str(&format!(
                "<p>{}</p>",
                line,
            ));
        }
    }

    html.push_str("</body></html>");

    Ok(html)
}

pub fn save(html: &String) -> Result<(), String> {
    let mut path = env::current_dir().map_err(|e| e.to_string())?;
    path.push("output");
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    path.push("index.html"); // TODO: Make the filename more dynamic based on the HTML content

    fs::write(&path, html).map_err(|e| e.to_string())?;

    println!("Saved to: {}", path.display());

    Ok(())
}
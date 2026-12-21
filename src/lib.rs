use std::{env, fs, path::Path};

pub fn extract_md_content(file: &str) -> Result<String, String> {
    fs::read_to_string(file).map_err(|err| err.to_string())
}

pub fn convert_to_html(content: &String) -> Result<String, String> {
    let mut html = String::from(
        r#"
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
    );

    let mut lines = content.lines().peekable();

    while let Some(line) = lines.next() {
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
        // Unordered Lists
        else if line.starts_with("- ") || line.starts_with("* ") || line.starts_with("* ") {
            let mut sub_html = String::from("<ul>");

            // First list item
            sub_html.push_str(&format!("<li>{}</li>", &line[2..]));

            while let Some(&next_line) = lines.peek() {
                if next_line.starts_with("- ") || next_line.starts_with("* ") {
                    let item = lines.next().unwrap();
                    sub_html.push_str(&format!("<li>{}</li>", &item[2..]));
                } else {
                    break;
                }
            }

            sub_html.push_str("</ul>");
            html.push_str(&sub_html);
        }
        // Ordered Lists
        else if let Some(first_item) = parse_ordered_item(line) {
            let mut sub_html = String::from("<ol>");

            // First list item
            sub_html.push_str(&format!("<li>{}</li>", first_item));

            while let Some(&next_line) = lines.peek() {
                if let Some(item) = parse_ordered_item(next_line) {
                    lines.next();
                    sub_html.push_str(&format!("<li>{}</li>", item));
                } else {
                    break;
                }
            }

            sub_html.push_str("</ol>");
            html.push_str(&sub_html);
        }
        // Images
        else if line.starts_with("![") && line.contains("](") {
            // TODO: Support linked image

            let mut alt_txt: &str = "";
            let mut src: &str = "";
            if let Some(alt_txt_end_idx) = line.find("](") {
                alt_txt = &line[2..alt_txt_end_idx];
                src = &line[alt_txt_end_idx + 2..line.len() - 1]
            }

            html.push_str(&format!("<img src=\"{}\" alt=\"{}\" />", src, alt_txt));
        }
        // Generic fallback: Just save raw line to the HTML
        else {
            html.push_str(&format!("<p>{}</p>", line,));
        }
    }

    html.push_str("</body></html>");

    html = parse_bold_texts(&html);
    html = parse_italic_texts(&html);
    html = parse_links(&html);

    Ok(html)
}

pub fn save(html: &String, md_file: &str) -> Result<(), String> {
    let mut out_path = env::current_dir().map_err(|e| e.to_string())?;
    out_path.push("output");
    fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;

    let md_file_path = Path::new(md_file);
    let md_file_stem: String = md_file_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("md-to-html-index")
        .to_string();

    out_path.push(format!("{}.html", md_file_stem));

    fs::write(&out_path, html).map_err(|e| e.to_string())?;

    println!("Saved to: {}", out_path.display());

    Ok(())
}

fn parse_ordered_item(line: &str) -> Option<&str> {
    let (prefix, rest) = line.split_once(". ")?;
    if !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_digit()) {
        Some(rest)
    } else {
        None
    }
}

fn parse_bold_texts(text: &str) -> String {
    replace_delimited(text, "**", "<strong>", "</strong>")
}

fn parse_italic_texts(text: &str) -> String {
    replace_delimited(text, "*", "<em>", "</em>")
}

fn parse_links(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = rest.find('[') {
        let after_txt_open = &rest[start + 1..];
        if let Some(end) = after_txt_open.find("](") {
            let link_txt = &after_txt_open[..end];
            let after_href_open = &after_txt_open[end + 2..];

            if let Some(href_end) = after_href_open.find(')') {
                let link_href = &after_href_open[..href_end];

                out.push_str(&rest[..start]);
                out.push_str("<a href=\"");
                out.push_str(link_href);
                out.push_str("\" target=\"_blank\">");
                out.push_str(link_txt);
                out.push_str("</a>");

                rest = &after_href_open[href_end + 1..];
                continue;
            }
        }

        // Not a valid `[text](url)` link; keep up through `[` and keep scanning
        out.push_str(&rest[..start + 1]);
        rest = after_txt_open;
    }

    out.push_str(rest);
    out
}

fn replace_delimited(text: &str, delimiter: &str, open: &str, close: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    // Look for the next opening delimiter
    while let Some(start) = rest.find(delimiter) {
        // Slice everything after the opening delimiter
        let after_open = &rest[start + delimiter.len()..];
        // Look for the matching closing delimiter
        if let Some(end) = after_open.find(delimiter) {
            // Append plain text before the opening delimiter
            out.push_str(&rest[..start]);
            // Wrap the inner text with the HTML open/close tags
            out.push_str(open);
            out.push_str(&after_open[..end]);
            out.push_str(close);
            // Advance past the closing delimiter
            rest = &after_open[end + delimiter.len()..];
        } else {
            // No closing delimiter found; stop and leave the rest as plain text
            break;
        }
    }

    // Append any remaining plain text after the last match (or all of it if none)
    out.push_str(rest);
    out
}

// TODO:
// - Parse code blocks into simple <pre> or <code> tags
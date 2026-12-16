use cintia_domain::ContentFormat;
use orgize::Org;
use pulldown_cmark::{Parser, html};

///render_to_html receives an input and a format
/// in accord with the format, parses it to html
/// and return a clean html string
pub fn render_to_html(input: &str, format: ContentFormat) -> String {
    let raw_html: String = match format {
        ContentFormat::Org => {
            let mut buf: Vec<u8> = Vec::new();
            if Org::parse(input).write_html(&mut buf).is_ok() {
                String::from_utf8_lossy(&buf).into_owned()
            } else {
                String::new()
            }
        }
        ContentFormat::Markdown => {
            let mut result = String::new();
            let parser = Parser::new(input);

            html::push_html(&mut result, parser);

            result
        }
        ContentFormat::Html => String::from(input),
        ContentFormat::PlainText => {
            let result = input
                .replace("&", "&amp;")
                .replace("<", "&lt;")
                .replace(">", "&gt;");

            format!("<pre>{}</pre>", result)
        }
    };

    ammonia::clean(&raw_html)
}

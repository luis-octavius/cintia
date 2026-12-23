use cintia_domain::ContentFormat;
use orgize::Org;
use pulldown_cmark::{Parser, html};

/// render_to_html receives an input and a text file format
/// parses it to html and return a clean html string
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

#[cfg(test)]
mod tests {
    // get the symbols of the parent file to the scope of this module
    use super::*;
    use cintia_domain::ContentFormat::*;

    // org tests
    #[test]
    fn parses_org_text_gracefully() {
        let input = "* Teste\n** Teste";
        let output = render_to_html(input, Org);

        assert_eq!(output, "<h1>Teste</h1><h2>Teste</h2>");
    }

    #[test]
    fn parses_unintentionally_markdown_in_org_text() {
        let input = "#### Teste\n#### Teste";
        let output = render_to_html(input, Org);

        // orgize returns a p with the text involved if no org syntax is provided
        assert_eq!(output, "<p>#### Teste\n#### Teste</p>");
    }

    // markdown tests
    #[test]
    fn parses_markdown_text_gracefully() {
        let input = "# Headline 1 \n1. Item 1\n2. Item 2";
        let output = render_to_html(input, Markdown);

        assert_eq!(
            output,
            "<h1>Headline 1</h1>\n<ol>\n<li>Item 1</li>\n<li>Item 2</li>\n</ol>\n"
        );
    }

    #[test]
    fn remove_script_html_in_markdown() {
        let input = "```html
<h1>Passou</h1>
<script>alert(1)</script>
```";
        let output = render_to_html(input, Markdown);

        assert!(!output.contains("<script>alert(1)</script>"));
        assert_eq!(
            output,
            "<pre><code>&lt;h1&gt;Passou&lt;/h1&gt;\n&lt;script&gt;alert(1)&lt;/script&gt;\n</code></pre>\n"
        );
    }

    #[test]
    fn remove_onclick_html_in_markdown() {
        let input = "<button onclick='alert(1)'>Oi</button>";
        let output = render_to_html(input, Markdown);

        assert!(!output.contains("<button onclick='alert(1)'>Oi</button>"));
        assert_eq!(output, "<p>Oi</p>\n");
    }

    // html tests
    #[test]
    fn parses_html_text_gracefully() {
        let input = "<html><body><h1>Teste</h1></body></html>";
        let output = render_to_html(input, Html);

        assert_eq!(output, "<h1>Teste</h1>");
    }

    #[test]
    fn remove_html_script_execution() {
        let input = "<script>alert(1)</script>";
        let output = render_to_html(input, Html);

        assert!(!output.contains("<script>alert(1)</script>"));
        assert_eq!(output, "");
    }

    // plaintext tests
    #[test]
    fn parses_plaintext_text_gracefully() {
        let input = "<h2>Headline 2</h2><stdio.h>";
        let output = render_to_html(input, PlainText);

        assert_eq!(
            output,
            "<pre>&lt;h2&gt;Headline 2&lt;/h2&gt;&lt;stdio.h&gt;</pre>"
        );
    }

    #[test]
    fn parses_ampersand_in_plaintext() {
        let input = "A & B";
        let output = render_to_html(input, PlainText);

        assert_eq!(output, "<pre>A &amp; B</pre>");
    }
}

use std::env;
use std::fs;
use std::io;
use std::path::Path;

use anyhow::{Context, Result};
use mdbook::book::{Book, BookItem, Chapter};
use mdbook::preprocess::CmdPreprocessor;
use mdbook::renderer::{HtmlHandlebars, RenderContext, Renderer};
use regex::{NoExpand, Regex};
use serde::{Deserialize, Serialize};

const METADATA_COMMENT_START: &str = "<!-- GPUI_METADATA ";
const METADATA_COMMENT_END: &str = " -->";
const DESCRIPTION_TAG: &str = r#"<meta name="description" content="[^"]*">"#;

#[derive(Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
struct Frontmatter {
    title: String,
    description: String,
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    if args == ["postprocess"] {
        return render();
    }
    if args == ["preprocess"] {
        return preprocess();
    }
    if let ["preprocess", "supports", renderer] = args.as_slice() {
        if *renderer != "gpui-html" {
            std::process::exit(1);
        }
        return Ok(());
    }
    anyhow::bail!("usage: mdbook-gpui-html preprocess [supports RENDERER] | postprocess");
}

fn preprocess() -> Result<()> {
    let (_context, mut book) = CmdPreprocessor::parse_input(io::stdin().lock())?;
    for_each_published_chapter(&mut book, |chapter, path| {
        let (metadata, markdown) = parse_chapter(&chapter.content)
            .with_context(|| format!("invalid frontmatter in {}", path.display()))?;
        chapter.content = embed_metadata(&metadata, markdown)?;
        Ok(())
    })?;
    serde_json::to_writer(io::stdout().lock(), &book)?;
    Ok(())
}

fn render() -> Result<()> {
    let mut context = RenderContext::from_json(io::stdin().lock())?;
    let mut html = context
        .config
        .get("output.gpui-html")
        .and_then(|value| value.as_table())
        .cloned()
        .context("missing [output.gpui-html]")?;
    html.remove("command");
    // `mdbook serve` writes its live-reload endpoint and local site URL here.
    if let Some(overrides) = context
        .config
        .get("output.html")
        .and_then(|value| value.as_table())
    {
        html.extend(overrides.clone());
    }
    context.config.set("output.html", html)?;

    let mut pages = Vec::new();
    for_each_published_chapter(&mut context.book, |chapter, path| {
        let (metadata, markdown) = take_metadata(&chapter.content)
            .with_context(|| format!("reading preprocessed metadata for {}", path.display()))?;
        pages.push((path.with_extension("html"), metadata));
        chapter.content = markdown.to_owned();
        Ok(())
    })?;

    HtmlHandlebars::new().render(&context)?;
    let description_tag = Regex::new(DESCRIPTION_TAG)?;
    if let Some((_, metadata)) = pages.first()
        && !pages
            .iter()
            .any(|(path, _)| path == Path::new("index.html"))
    {
        write_metadata(
            &context.destination.join("index.html"),
            metadata,
            &description_tag,
        )?;
    }
    for (path, metadata) in pages {
        write_metadata(&context.destination.join(path), &metadata, &description_tag)?;
    }
    Ok(())
}

fn for_each_published_chapter(
    book: &mut Book,
    mut process: impl FnMut(&mut Chapter, &Path) -> Result<()>,
) -> Result<()> {
    let mut result = Ok(());
    book.for_each_mut(|item| {
        if result.is_err() {
            return;
        }
        let BookItem::Chapter(chapter) = item else {
            return;
        };
        let Some(path) = chapter.path.clone() else {
            return;
        };
        result = process(chapter, &path);
    });
    result
}

fn embed_metadata(metadata: &Frontmatter, markdown: &str) -> Result<String> {
    let metadata = serde_json::to_string(metadata)?
        .replace('-', "\\u002d")
        .replace("{{", "\\u007b{");
    Ok(format!(
        "{METADATA_COMMENT_START}{metadata}{METADATA_COMMENT_END}\n{markdown}"
    ))
}

fn take_metadata(input: &str) -> Result<(Frontmatter, &str)> {
    let (comment, markdown) = input.split_once('\n').context("missing metadata line")?;
    let metadata = comment
        .strip_prefix(METADATA_COMMENT_START)
        .and_then(|comment| comment.strip_suffix(METADATA_COMMENT_END))
        .context("missing metadata comment")?;
    Ok((serde_json::from_str(metadata)?, markdown))
}

fn parse_chapter(input: &str) -> Result<(Frontmatter, &str)> {
    let mut lines = input.split_inclusive('\n');
    let fence = lines.next().context("missing opening `---`")?;
    anyhow::ensure!(
        fence.trim_end_matches(['\r', '\n']) == "---",
        "expected opening `---`"
    );
    let mut end = fence.len();
    for line in lines {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            let metadata: Frontmatter = serde_yaml_ng::from_str(&input[fence.len()..end])?;
            anyhow::ensure!(
                !metadata.title.trim().is_empty(),
                "`title` must not be empty"
            );
            anyhow::ensure!(
                !metadata.description.trim().is_empty(),
                "`description` must not be empty"
            );
            return Ok((metadata, &input[end + line.len()..]));
        }
        end += line.len();
    }
    anyhow::bail!("missing closing `---`")
}

fn write_metadata(path: &Path, metadata: &Frontmatter, description_tag: &Regex) -> Result<()> {
    let html = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let html = apply_metadata(&html, metadata, description_tag)
        .with_context(|| format!("updating metadata in {}", path.display()))?;
    fs::write(path, html).with_context(|| format!("writing {}", path.display()))
}

fn apply_metadata(html: &str, metadata: &Frontmatter, description_tag: &Regex) -> Result<String> {
    let (head, body) = html.split_once("</head>").context("missing HTML head")?;
    let (before_title, title) = head.split_once("<title>").context("missing HTML title")?;
    let (_, after_title) = title
        .split_once("</title>")
        .context("unclosed HTML title")?;
    anyhow::ensure!(
        description_tag.is_match(after_title),
        "missing HTML description"
    );
    let description = format!(
        r#"<meta name="description" content="{}">"#,
        escape_html(&metadata.description)
    );
    let after_title = description_tag.replace(after_title, NoExpand(&description));
    let title = escape_html(&metadata.title);
    Ok(format!(
        "{before_title}<title>{title}</title>{after_title}</head>{body}"
    ))
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_round_trips_without_changing_markdown() -> Result<()> {
        let input = "---\r\ntitle: 'Rust & GPUI -->'\r\ndescription: >-\r\n  Open a window\r\n  with {{#include GPUI}}.\r\n---\r\n\r\n# Window\r\n";
        let (metadata, markdown) = parse_chapter(input)?;
        assert_eq!(metadata.title, "Rust & GPUI -->");
        assert_eq!(
            metadata.description,
            "Open a window with {{#include GPUI}}."
        );
        assert_eq!(markdown, "\r\n# Window\r\n");
        let chapter = embed_metadata(&metadata, markdown)?;
        assert_eq!(chapter.matches("-->").count(), 1);
        assert!(!chapter.contains("{{#include"));
        assert_eq!(take_metadata(&chapter)?, (metadata, markdown));
        Ok(())
    }

    #[test]
    fn frontmatter_requires_both_fields() {
        for input in [
            "# Missing frontmatter",
            "---\ntitle: Unclosed\n",
            "---\ntitle: Missing description\n---\n",
            "---\ntitle: ' '\ndescription: Empty title\n---\n",
            "---\ntitle: New field\ndescription: Detail\nunknown: typo\n---\n",
        ] {
            assert!(parse_chapter(input).is_err(), "{input}");
        }
    }

    #[test]
    fn metadata_replaces_only_the_head_and_escapes_values() -> Result<()> {
        let html = r#"<head><title>Default</title><meta name="description" content="Default"></head><body><title>SVG</title></body>"#;
        let metadata = Frontmatter {
            title: "Window <T>".to_owned(),
            description: r#"Say "hello" & pay $1."#.to_owned(),
        };
        assert_eq!(
            apply_metadata(html, &metadata, &Regex::new(DESCRIPTION_TAG)?)?,
            r#"<head><title>Window &lt;T&gt;</title><meta name="description" content="Say &quot;hello&quot; &amp; pay $1."></head><body><title>SVG</title></body>"#
        );
        Ok(())
    }
}

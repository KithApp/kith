mod builder;
mod spoilers;

use matrix_sdk::ruma::html::Html;

use crate::{Block, RichText, Span, SpanStyle, linkify::linkify, one_line::without_towers};

use builder::Builder;
pub(crate) use spoilers::{hide_spoilers, mark_spoilers, show_spoilers};

pub(crate) fn plain(text: &str) -> RichText {
    let mut rich = RichText {
        blocks: vec![Block {
            spans: vec![Span {
                text: without_towers(text).into(),
                style: SpanStyle::default(),
                link: None,
                emoticon: None,
            }],
            ..Block::default()
        }],
    };
    linkify(&mut rich);
    rich
}

pub(crate) fn from_html(html: &str) -> RichText {
    let document = Html::parse(html);
    let mut builder = Builder::default();
    for child in document.children() {
        builder.visit(&child, SpanStyle::default(), None);
    }
    builder.finish_block();
    linkify(&mut builder.rich);
    builder.rich
}

#[cfg(test)]
mod tests {
    use crate::BlockKind;

    use super::*;

    pub(super) fn texts(rich: &RichText) -> Vec<(BlockKind, Vec<&str>)> {
        rich.blocks
            .iter()
            .map(|block| {
                (
                    block.kind,
                    block.spans.iter().map(|span| &*span.text).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn inline_styles_links_and_blocks_are_kept() {
        let rich = from_html(
            "<mx-reply><blockquote>old</blockquote></mx-reply>hi <b>bold <i>both</i></b> \
             <a href=\"https://example.org\">link</a><pre><code>let x = 1;\n</code></pre>",
        );
        assert_eq!(
            texts(&rich),
            vec![
                (
                    BlockKind::Paragraph,
                    vec!["hi ", "bold ", "both", " ", "link"]
                ),
                (BlockKind::Code, vec!["let x = 1;"]),
            ]
        );
        let spans = &rich.blocks[0].spans;
        assert!(spans[2].style.bold && spans[2].style.italic);
        assert_eq!(spans[4].link.as_deref(), Some("https://example.org"));
        assert!(rich.blocks[1].spans[0].style.code);
    }

    #[test]
    fn source_newlines_collapse_but_breaks_stay() {
        let rich = from_html("<p>First line<br />\nSecond  line</p>\n<p>Third</p>");
        assert_eq!(
            texts(&rich),
            vec![
                (BlockKind::Paragraph, vec!["First line\nSecond line"]),
                (BlockKind::Paragraph, vec!["Third"]),
            ]
        );
    }

    #[test]
    fn emoticons_become_inline_spans_with_their_alt_text() {
        let rich = from_html(
            "hi <img data-mx-emoticon src=\"mxc://localhost/blob\" alt=\":blob:\" height=\"32\">\
             <img src=\"mxc://localhost/cat\" title=\":cat:\"> <img src=\"https://x.org/a.png\">ok",
        );
        assert_eq!(
            texts(&rich),
            vec![(BlockKind::Paragraph, vec!["hi ", ":blob:", ":cat:", " ok"])]
        );
        let spans = &rich.blocks[0].spans;
        assert_eq!(
            spans[1].emoticon.as_ref().map(|media| &*media.key),
            Some("mxc://localhost/blob")
        );
        assert!(spans[2].emoticon.is_some());
        assert!(spans[0].emoticon.is_none() && spans[3].emoticon.is_none());
    }

    #[test]
    fn line_breaks_and_quotes_split_correctly() {
        let rich = from_html("one<br>two<blockquote>quoted</blockquote>after");
        assert_eq!(
            texts(&rich),
            vec![
                (BlockKind::Paragraph, vec!["one\ntwo"]),
                (BlockKind::Quote, vec!["quoted"]),
                (BlockKind::Paragraph, vec!["after"]),
            ]
        );
    }

    #[test]
    fn lists_keep_their_numbers_and_nesting() {
        let rich = from_html(
            "<ol start=\"3\"><li>three<ul><li><p>inner</p><p>more</p></li></ul></li><li>four</li></ol>",
        );
        let shape: Vec<_> = rich
            .blocks
            .iter()
            .map(|block| {
                (
                    block.kind,
                    block.number,
                    block.indent,
                    &*block.spans[0].text,
                )
            })
            .collect();
        assert_eq!(
            shape,
            vec![
                (BlockKind::ListItem, Some(3), 0, "three"),
                (BlockKind::ListItem, None, 1, "inner"),
                (BlockKind::Paragraph, None, 1, "more"),
                (BlockKind::ListItem, Some(4), 0, "four"),
            ]
        );
    }

    #[test]
    fn quoted_paragraphs_tables_and_rules_keep_their_kind() {
        let rich = from_html(
            "<blockquote>\n<p>one</p>\n<pre><code class=\"language-rust\">fn</code></pre></blockquote><hr>\
             <table><tr><th>a</th><th>b</th></tr><tr><td>1</td><td>2</td></tr></table>",
        );
        assert_eq!(
            texts(&rich),
            vec![
                (BlockKind::Quote, vec!["one"]),
                (BlockKind::Code, vec!["fn"]),
                (BlockKind::Rule, vec![]),
                (BlockKind::TableHeader, vec!["a\tb"]),
                (BlockKind::TableRow, vec!["1\t2"]),
            ]
        );
        assert!(rich.blocks[1].quoted);
        assert_eq!(rich.blocks[1].language.as_deref(), Some("rust"));
    }

    #[test]
    fn colors_formulas_and_spoiler_reasons_are_read_and_odd_links_dropped() {
        let rich = from_html(
            "<span data-mx-color=\"#ff0000\">red</span><span data-mx-spoiler=\"ending\">dies</span>\
             <span data-mx-maths=\"x^2\"><code>x squared</code></span><a href=\"javascript:x\">no</a>",
        );
        let spans = &rich.blocks[0].spans;
        assert_eq!(spans[0].style.color, Some(0xff0000));
        assert_eq!(&*spans[1].text, "(ending) ");
        assert!(!spans[1].style.spoiler && spans[2].style.spoiler);
        assert_eq!((&*spans[3].text, spans[3].style.math), ("x^2", true));
        assert_eq!(spans[4].link, None);
    }
}

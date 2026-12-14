use std::sync::Arc;

use matrix_sdk::ruma::{
    OwnedMxcUri,
    events::room::MediaSource,
    html::{NodeData, NodeRef},
};

use crate::{Block, BlockKind, MediaRef, RichText, Span, SpanStyle, one_line::without_towers};

const LINE_BREAK: &str = "\n";
const CELL_BREAK: &str = "\t";
const LANGUAGE_PREFIX: &str = "language-";
const LINK_SCHEMES: [&str; 6] = ["https", "http", "ftp", "mailto", "magnet", "matrix"];
const FIRST_NUMBER: u32 = 1;
const MAX_DEPTH: usize = 100;
const MXC_PREFIX: &str = "mxc://";
const FALLBACK_ALT: &str = ":emoji:";
const SPOILER_ATTRIBUTE: &str = "data-mx-spoiler";

#[derive(Default)]
pub(super) struct Builder {
    pub(super) rich: RichText,
    spans: Vec<Span>,
    lists: Vec<Option<u32>>,
    item: Option<Option<u32>>,
    quoted: bool,
    code: bool,
    heading: u8,
    row: Option<BlockKind>,
    language: Option<Arc<str>>,
    depth: usize,
}

impl Builder {
    pub(super) fn visit(&mut self, node: &NodeRef, style: SpanStyle, link: Option<&Arc<str>>) {
        match node.data() {
            NodeData::Text(text) if self.code => self.push_text(&text.borrow(), style, link),
            NodeData::Text(text) => {
                let collapsed = collapse_whitespace(&text.borrow(), self.at_line_start());
                self.push_text(&collapsed, style, link);
            }
            NodeData::Element(element) if self.depth < MAX_DEPTH => {
                let attributes = element.attrs.borrow();
                let attribute = |wanted: &str| {
                    attributes
                        .iter()
                        .find(|attribute| attribute.name.local.as_ref() == wanted)
                        .map(|attribute| attribute.value.to_string())
                };
                self.depth += 1;
                self.element(node, element.name.local.as_ref(), &attribute, style, link);
                self.depth -= 1;
            }
            NodeData::Element(_) | NodeData::Document | NodeData::Other => {}
        }
    }

    fn element(
        &mut self,
        node: &NodeRef,
        name: &str,
        attribute: &dyn Fn(&str) -> Option<String>,
        style: SpanStyle,
        link: Option<&Arc<str>>,
    ) {
        match name {
            "mx-reply" => {}
            "br" => self.push_text(LINE_BREAK, style, link),
            "hr" => {
                self.finish_block();
                self.rich.blocks.push(Block {
                    kind: BlockKind::Rule,
                    quoted: self.quoted,
                    ..Block::default()
                });
            }
            "img" => self.image(attribute, style, link),
            "ul" | "ol" => {
                let start = attribute("start").and_then(|start| start.parse().ok());
                self.finish_block();
                self.lists
                    .push((name == "ol").then(|| start.unwrap_or(FIRST_NUMBER)));
                self.children(node, style, link);
                self.finish_block();
                self.lists.pop();
            }
            "li" => {
                self.finish_block();
                let number = self.lists.last_mut().and_then(|next| {
                    let number = (*next)?;
                    *next = Some(number.saturating_add(1));
                    Some(number)
                });
                self.item = Some(number);
                self.children(node, style, link);
                self.finish_block();
                self.item = None;
            }
            "blockquote" => {
                self.finish_block();
                let outer = std::mem::replace(&mut self.quoted, true);
                self.children(node, style, link);
                self.finish_block();
                self.quoted = outer;
            }
            "pre" => {
                self.finish_block();
                self.code = true;
                self.children(node, style, link);
                self.finish_block();
                self.code = false;
                self.language = None;
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.finish_block();
                self.heading = name.as_bytes()[1] - b'0';
                self.children(node, style, link);
                self.finish_block();
                self.heading = 0;
            }
            "tr" => {
                self.finish_block();
                self.row = Some(BlockKind::TableRow);
                self.children(node, style, link);
                self.finish_block();
                self.row = None;
            }
            "td" | "th" => {
                if !self.spans.is_empty() {
                    self.push_text(CELL_BREAK, SpanStyle::default(), None);
                }
                if name == "th" {
                    self.row = Some(BlockKind::TableHeader);
                }
                self.children(node, style, link);
            }
            "p" | "div" | "details" | "summary" | "caption" | "table" => {
                self.finish_block();
                let style = SpanStyle {
                    bold: style.bold || name == "summary",
                    ..style
                };
                self.inline(node, attribute, style, link);
                self.finish_block();
            }
            "a" => {
                let href = attribute("href")
                    .filter(|href| allowed_link(href))
                    .map(Arc::<str>::from);
                self.children(node, style, href.as_ref().or(link));
            }
            "code" => {
                if self.code {
                    self.language = attribute("class").and_then(|class| {
                        class
                            .split_whitespace()
                            .find_map(|class| class.strip_prefix(LANGUAGE_PREFIX))
                            .map(Arc::from)
                    });
                }
                self.children(
                    node,
                    SpanStyle {
                        code: true,
                        ..style
                    },
                    link,
                );
            }
            "span" | "font" => self.inline(node, attribute, style, link),
            _ => self.children(node, style.with_tag(name), link),
        }
    }

    fn inline(
        &mut self,
        node: &NodeRef,
        attribute: &dyn Fn(&str) -> Option<String>,
        mut style: SpanStyle,
        link: Option<&Arc<str>>,
    ) {
        if let Some(reason) = attribute(SPOILER_ATTRIBUTE) {
            if !reason.trim().is_empty() {
                self.push_text(&format!("({}) ", reason.trim()), style, link);
            }
            style.spoiler = true;
        }
        let color = |names: [&str; 2]| {
            names
                .iter()
                .find_map(|name| attribute(name))
                .as_deref()
                .and_then(parse_color)
        };
        style.color = color(["data-mx-color", "color"]).or(style.color);
        style.background = color(["data-mx-bg-color", "data-mx-bg-color"]).or(style.background);
        if let Some(formula) = attribute("data-mx-maths") {
            style.math = true;
            self.push_text(&formula, style, link);
            return;
        }
        self.children(node, style, link);
    }

    fn image(
        &mut self,
        attribute: &dyn Fn(&str) -> Option<String>,
        style: SpanStyle,
        link: Option<&Arc<str>>,
    ) {
        if let Some(media) = attribute("src").and_then(|src| emoticon_media(&src)) {
            let alt = attribute("alt")
                .or_else(|| attribute("title"))
                .unwrap_or_else(|| FALLBACK_ALT.to_string());
            self.spans.push(Span {
                text: alt.into(),
                style,
                link: link.cloned(),
                emoticon: Some(media),
            });
        }
    }

    pub(super) fn children(&mut self, node: &NodeRef, style: SpanStyle, link: Option<&Arc<str>>) {
        for child in node.children() {
            self.visit(&child, style, link);
        }
    }

    fn at_line_start(&self) -> bool {
        self.spans
            .last()
            .is_none_or(|span| span.text.ends_with(LINE_BREAK) || &*span.text == CELL_BREAK)
    }

    fn push_text(&mut self, text: &str, style: SpanStyle, link: Option<&Arc<str>>) {
        if text.is_empty() {
            return;
        }
        if let Some(last) = self.spans.last_mut()
            && last.style == style
            && last.link.as_ref() == link
            && last.emoticon.is_none()
        {
            last.text = format!("{}{text}", last.text).into();
            return;
        }
        self.spans.push(Span {
            text: without_towers(text).into(),
            style,
            link: link.cloned(),
            emoticon: None,
        });
    }

    pub(super) fn finish_block(&mut self) {
        if self.spans.is_empty() {
            return;
        }
        if let Some(last) = self.spans.last_mut()
            && last.emoticon.is_none()
        {
            let trimmed = last.text.trim_end_matches('\n');
            if trimmed.len() != last.text.len() {
                last.text = trimmed.into();
            }
        }
        let mut block = Block {
            indent: u8::try_from(self.lists.len().saturating_sub(1)).unwrap_or(u8::MAX),
            quoted: self.quoted,
            ..Block::default()
        };
        block.kind = if self.code {
            block.language = self.language.take();
            BlockKind::Code
        } else if self.heading > 0 {
            block.level = self.heading;
            BlockKind::Heading
        } else if let Some(row) = self.row {
            row
        } else if let Some(number) = self.item.take() {
            block.number = number;
            BlockKind::ListItem
        } else if self.quoted {
            BlockKind::Quote
        } else {
            BlockKind::Paragraph
        };
        block.spans = std::mem::take(&mut self.spans);
        self.rich.blocks.push(block);
    }
}

fn allowed_link(href: &str) -> bool {
    href.split_once(':')
        .is_some_and(|(scheme, _)| LINK_SCHEMES.contains(&&*scheme.to_ascii_lowercase()))
}

fn parse_color(value: &str) -> Option<u32> {
    let digits = value.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    u32::from_str_radix(digits, 16).ok()
}

fn emoticon_media(src: &str) -> Option<MediaRef> {
    if !src.starts_with(MXC_PREFIX) {
        return None;
    }
    let uri = OwnedMxcUri::from(src);
    uri.is_valid()
        .then(|| MediaRef::new(&MediaSource::Plain(uri)))
}

fn collapse_whitespace(text: &str, at_line_start: bool) -> String {
    let mut collapsed = String::with_capacity(text.len());
    let mut previous_space = at_line_start;
    for character in text.chars() {
        if character.is_whitespace() {
            if !previous_space {
                collapsed.push(' ');
            }
            previous_space = true;
        } else {
            collapsed.push(character);
            previous_space = false;
        }
    }
    collapsed
}

impl SpanStyle {
    fn with_tag(self, tag: &str) -> Self {
        match tag {
            "b" | "strong" => Self { bold: true, ..self },
            "i" | "em" => Self {
                italic: true,
                ..self
            },
            "del" | "s" | "strike" => Self {
                strike: true,
                ..self
            },
            "u" | "ins" => Self {
                underline: true,
                ..self
            },
            "sup" => Self {
                superscript: true,
                ..self
            },
            "sub" => Self {
                subscript: true,
                ..self
            },
            _ => self,
        }
    }
}

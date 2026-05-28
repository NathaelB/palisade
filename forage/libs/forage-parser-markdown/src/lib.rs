//! Adapter `DocumentParser` : découpe le texte normalisé en canaux.
//!
//! Implémentation MVP par scanner linéaire :
//! - `<!-- ... -->` → `HtmlComment`
//! - blocs ` ```...``` ` → `CodeBlock`
//! - le reste → `Prose`
//!
//! Déterministe et sans dépendance externe. Une évolution vers `comrak` ou
//! `pulldown-cmark` reste possible derrière ce port sans toucher au reste.

use forage_domain::{Channel, ChannelKind};
use forage_ports::DocumentParser;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MarkdownParserError {}

pub struct MarkdownParser;

impl MarkdownParser {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MarkdownParser {
    fn default() -> Self {
        Self::new()
    }
}

impl DocumentParser for MarkdownParser {
    type Error = MarkdownParserError;

    fn parse(&self, text: &str) -> Result<Vec<Channel>, Self::Error> {
        Ok(scan(text))
    }
}

fn scan(text: &str) -> Vec<Channel> {
    let bytes = text.as_bytes();
    let mut channels = Vec::new();
    let mut i = 0;
    let mut prose_start = 0usize;

    let flush_prose = |channels: &mut Vec<Channel>, start: usize, end: usize, text: &str| {
        if end > start {
            channels.push(Channel {
                kind: ChannelKind::Prose,
                text: text[start..end].to_string(),
                base: start,
            });
        }
    };

    while i < bytes.len() {
        if starts_with(bytes, i, b"<!--") {
            flush_prose(&mut channels, prose_start, i, text);
            let body_start = i + 4;
            let end = find(bytes, body_start, b"-->").unwrap_or(bytes.len());
            channels.push(Channel {
                kind: ChannelKind::HtmlComment,
                text: text[body_start..end].to_string(),
                base: body_start,
            });
            i = end + if end + 3 <= bytes.len() { 3 } else { 0 };
            prose_start = i;
            continue;
        }
        if starts_with(bytes, i, b"```") {
            flush_prose(&mut channels, prose_start, i, text);
            let body_start = i + 3;
            // Skip optional language line.
            let nl = find_byte(bytes, body_start, b'\n').unwrap_or(bytes.len());
            let code_start = if nl < bytes.len() { nl + 1 } else { nl };
            let end = find(bytes, code_start, b"```").unwrap_or(bytes.len());
            channels.push(Channel {
                kind: ChannelKind::CodeBlock,
                text: text[code_start..end].to_string(),
                base: code_start,
            });
            i = end + if end + 3 <= bytes.len() { 3 } else { 0 };
            prose_start = i;
            continue;
        }
        i += 1;
    }
    flush_prose(&mut channels, prose_start, bytes.len(), text);
    channels
}

fn starts_with(haystack: &[u8], pos: usize, needle: &[u8]) -> bool {
    haystack.len() >= pos + needle.len() && &haystack[pos..pos + needle.len()] == needle
}

fn find(haystack: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || from > haystack.len() {
        return None;
    }
    let end = haystack.len().saturating_sub(needle.len());
    for i in from..=end {
        if &haystack[i..i + needle.len()] == needle {
            return Some(i);
        }
    }
    None
}

fn find_byte(haystack: &[u8], from: usize, b: u8) -> Option<usize> {
    haystack[from..]
        .iter()
        .position(|x| *x == b)
        .map(|p| p + from)
}

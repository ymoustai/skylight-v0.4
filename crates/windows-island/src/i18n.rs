//! English-only interface strings.

use std::fmt::{self, Write};

pub fn chinese() -> bool { false }
pub fn turkish() -> bool { false }
pub fn khmer() -> bool { false }

pub fn sandbox_text(s: &str) -> std::borrow::Cow<'_, str> {
    std::borrow::Cow::Borrowed(s)
}

pub fn tr(s: &str) -> &str {
    s
}

pub fn tr_ctx<'a>(s: &'a str, _ctx: &str) -> &'a str {
    s
}

/// Fills positional `{}` and named `{name}` placeholders in an English string.
pub fn fill(template: &str, args: &[(&str, &dyn fmt::Display)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    let mut pos = 0;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let key = &after[..close];
        let found = if key.is_empty() {
            let value = args.iter().filter(|(name, _)| name.is_empty()).nth(pos);
            pos += 1;
            value
        } else {
            args.iter().find(|(name, _)| *name == key)
        };
        match found {
            Some((_, value)) => { let _ = write!(out, "{value}"); }
            None => { out.push('{'); out.push_str(key); out.push('}'); }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(target_os = "linux")]
pub fn khmer_words() -> &'static [(&'static str, &'static str)] { &[] }

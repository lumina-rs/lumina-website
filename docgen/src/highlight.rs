//! Lightweight compile-time syntax highlighter emitting the exact WCAG-AA CSS
//! span classes defined in `style.css` (`.kw`, `.fn`, `.str`, `.num`, `.cm`).

pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn highlight_code(lang: &str, code: &str) -> String {
    let norm = lang.trim().to_ascii_lowercase();
    match norm.as_str() {
        "rust" | "rs" => highlight_rust(code),
        "json" => highlight_json(code),
        "toml" => highlight_toml(code),
        "bash" | "sh" | "shell" | "zsh" => highlight_shell(code),
        _ => escape_html(code),
    }
}

fn push_span(out: &mut String, cls: &str, text: &str) {
    out.push_str("<span class=\"");
    out.push_str(cls);
    out.push_str("\">");
    out.push_str(&escape_html(text));
    out.push_str("</span>");
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

fn highlight_rust(code: &str) -> String {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(code.len() + code.len() / 3);
    let mut i = 0;

    while i < len {
        // Line comment
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            push_span(&mut out, "cm", &code[start..i]);
            continue;
        }
        // Block comment
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            if i + 1 < len {
                i += 2;
            } else {
                i = len;
            }
            push_span(&mut out, "cm", &code[start..i]);
            continue;
        }
        // String literal
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            push_span(&mut out, "str", &code[start..i]);
            continue;
        }
        // Number literal
        if bytes[i].is_ascii_digit() && (i == 0 || !is_ident_continue(bytes[i - 1])) {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric()
                    || bytes[i] == b'_'
                    || (bytes[i] == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit()))
            {
                i += 1;
            }
            push_span(&mut out, "num", &code[start..i]);
            continue;
        }
        // Identifier / keyword / function call / macro
        if is_ident_start(bytes[i]) {
            let start = i;
            while i < len && is_ident_continue(bytes[i]) {
                i += 1;
            }
            let word = &code[start..i];
            if RUST_KEYWORDS.contains(&word) {
                push_span(&mut out, "kw", word);
            } else if i < len && (bytes[i] == b'(' || bytes[i] == b'!') {
                if bytes[i] == b'!' {
                    i += 1;
                    push_span(&mut out, "fn", &code[start..i]);
                } else {
                    push_span(&mut out, "fn", word);
                }
            } else {
                out.push_str(&escape_html(word));
            }
            continue;
        }
        // Copy one UTF-8 character safely
        if let Some(ch) = code[i..].chars().next() {
            match ch {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&#39;"),
                _ => out.push(ch),
            }
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn highlight_json(code: &str) -> String {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(code.len() + code.len() / 3);
    let mut i = 0;

    while i < len {
        // Allow // comments in annotated JSON snippets
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            push_span(&mut out, "cm", &code[start..i]);
            continue;
        }
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            // Look ahead past whitespace to distinguish object key vs string value
            let mut look = i;
            while look < len && bytes[look].is_ascii_whitespace() {
                look += 1;
            }
            let cls = if look < len && bytes[look] == b':' {
                "fn"
            } else {
                "str"
            };
            push_span(&mut out, cls, &code[start..i]);
            continue;
        }
        if bytes[i].is_ascii_digit()
            || (bytes[i] == b'-' && i + 1 < len && bytes[i + 1].is_ascii_digit())
        {
            let start = i;
            if bytes[i] == b'-' {
                i += 1;
            }
            while i < len
                && (bytes[i].is_ascii_digit()
                    || matches!(bytes[i], b'.' | b'e' | b'E' | b'+' | b'-'))
            {
                i += 1;
            }
            push_span(&mut out, "num", &code[start..i]);
            continue;
        }
        if is_ident_start(bytes[i]) {
            let start = i;
            while i < len && is_ident_continue(bytes[i]) {
                i += 1;
            }
            let word = &code[start..i];
            if matches!(word, "true" | "false" | "null") {
                push_span(&mut out, "kw", word);
            } else {
                out.push_str(&escape_html(word));
            }
            continue;
        }
        if let Some(ch) = code[i..].chars().next() {
            out.push_str(&escape_html(&ch.to_string()));
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn highlight_toml(code: &str) -> String {
    let mut out = String::with_capacity(code.len() + code.len() / 3);
    for (idx, line) in code.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            push_span(&mut out, "cm", line);
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            push_span(&mut out, "kw", line);
            continue;
        }
        // Key = value
        if let Some(eq_pos) = line.find('=') {
            let lhs = &line[..eq_pos];
            let rhs = &line[eq_pos + 1..];
            push_span(&mut out, "fn", lhs);
            out.push('=');
            out.push_str(&highlight_toml_value(rhs));
        } else {
            out.push_str(&escape_html(line));
        }
    }
    out
}

fn highlight_toml_value(val: &str) -> String {
    let bytes = val.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(val.len() + 16);
    let mut i = 0;

    while i < len {
        if bytes[i] == b'#' {
            push_span(&mut out, "cm", &val[i..]);
            break;
        }
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            let start = i;
            i += 1;
            while i < len {
                if quote == b'"' && bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                } else if bytes[i] == quote {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            push_span(&mut out, "str", &val[start..i]);
            continue;
        }
        if bytes[i].is_ascii_digit()
            || (bytes[i] == b'-' && i + 1 < len && bytes[i + 1].is_ascii_digit())
        {
            let start = i;
            if bytes[i] == b'-' {
                i += 1;
            }
            while i < len && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'.' | b'_')) {
                i += 1;
            }
            push_span(&mut out, "num", &val[start..i]);
            continue;
        }
        if is_ident_start(bytes[i]) {
            let start = i;
            while i < len && is_ident_continue(bytes[i]) {
                i += 1;
            }
            let word = &val[start..i];
            if matches!(word, "true" | "false") {
                push_span(&mut out, "kw", word);
            } else {
                out.push_str(&escape_html(word));
            }
            continue;
        }
        if let Some(ch) = val[i..].chars().next() {
            out.push_str(&escape_html(&ch.to_string()));
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn highlight_shell(code: &str) -> String {
    let mut out = String::with_capacity(code.len() + code.len() / 3);
    for (idx, line) in code.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            push_span(&mut out, "cm", line);
            continue;
        }
        let bytes = line.as_bytes();
        let len = bytes.len();
        let mut i = 0;
        let mut at_cmd = true;
        while i < len {
            if bytes[i] == b'#' && (i == 0 || bytes[i - 1].is_ascii_whitespace()) {
                push_span(&mut out, "cm", &line[i..]);
                break;
            }
            if bytes[i] == b'"' || bytes[i] == b'\'' {
                let quote = bytes[i];
                let start = i;
                i += 1;
                while i < len {
                    if quote == b'"' && bytes[i] == b'\\' && i + 1 < len {
                        i += 2;
                    } else if bytes[i] == quote {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
                push_span(&mut out, "str", &line[start..i]);
                at_cmd = false;
                continue;
            }
            if bytes[i].is_ascii_whitespace() {
                out.push(bytes[i] as char);
                i += 1;
                continue;
            }
            let start = i;
            while i < len && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'"' | b'\'') {
                i += 1;
            }
            let tok = &line[start..i];
            if matches!(tok, "&&" | "||" | "|" | ";") {
                out.push_str(&escape_html(tok));
                at_cmd = true;
            } else if at_cmd
                && matches!(
                    tok,
                    "export" | "cd" | "if" | "then" | "fi" | "for" | "in" | "do" | "done"
                )
            {
                push_span(&mut out, "kw", tok);
                at_cmd = tok == "export";
            } else if at_cmd {
                if let Some(eq) = tok.find('=') {
                    push_span(&mut out, "fn", &tok[..eq]);
                    out.push('=');
                    push_span(&mut out, "str", &tok[eq + 1..]);
                } else {
                    push_span(&mut out, "fn", tok);
                    at_cmd = false;
                }
            } else if tok.starts_with('$') {
                push_span(&mut out, "kw", tok);
            } else if tok.starts_with("--") || (tok.starts_with('-') && tok.len() > 1) {
                push_span(&mut out, "num", tok);
            } else {
                out.push_str(&escape_html(tok));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_rust_keywords_and_strings() {
        let out = highlight_code("rust", "pub fn save(s: &str) { let x = 42; // ok\n}");
        assert!(out.contains("<span class=\"kw\">pub</span>"));
        assert!(out.contains("<span class=\"fn\">save</span>"));
        assert!(out.contains("<span class=\"num\">42</span>"));
        assert!(out.contains("<span class=\"cm\">// ok</span>"));
    }

    #[test]
    fn highlights_json_keys_and_values() {
        let out = highlight_code("json", "{\"name\": \"Chart\", \"min\": 0, \"ok\": true}");
        assert!(out.contains("<span class=\"fn\">&quot;name&quot;</span>"));
        assert!(out.contains("<span class=\"str\">&quot;Chart&quot;</span>"));
        assert!(out.contains("<span class=\"num\">0</span>"));
        assert!(out.contains("<span class=\"kw\">true</span>"));
    }
}

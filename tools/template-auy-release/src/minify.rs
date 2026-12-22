//! Minificação estável do perfil `minified` do release.
//!
//! Roda somente na ferramenta de build, nunca em request e nunca nas crates publicáveis.
//! A transformação é conservadora: conteúdo de `script`, `style`, `pre` e `textarea` é
//! preservado byte a byte; fora deles, runs de whitespace viram um único espaço, comentários
//! comuns são removidos e o restante do markup é copiado sem reinterpretação.

use std::fmt;

const PRESERVED: [&str; 4] = ["pre", "textarea", "script", "style"];

/// Erro de entrada malformada que impediria uma minificação segura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinifyError {
    /// Comentário `<!--` sem fechamento `-->`.
    UnterminatedComment,
    /// Tag ou declaração `<...` sem `>`.
    UnterminatedTag,
    /// Elemento cujo conteúdo é preservado ficou sem tag de fechamento.
    UnterminatedElement(&'static str),
}

impl fmt::Display for MinifyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnterminatedComment => formatter.write_str("comentário HTML sem fechamento"),
            Self::UnterminatedTag => formatter.write_str("tag HTML sem fechamento"),
            Self::UnterminatedElement(name) => {
                write!(formatter, "elemento `{name}` sem fechamento")
            }
        }
    }
}

impl std::error::Error for MinifyError {}

/// Minifica um documento HTML de forma determinística.
///
/// O perfil não é escolhido por request: a saída é um artefato de build. Whitespace fora de
/// `script`/`style`/`pre`/`textarea` é colapsado em um espaço; tags, atributos, entidades e
/// texto são preservados. Comentários condicionais legados (`[if`) permanecem.
///
/// # Errors
///
/// [`MinifyError`] quando um comentário, tag ou elemento preservado não fecha.
pub fn minify_document(input: &str) -> Result<String, MinifyError> {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut cursor = 0;

    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if byte == b'<' {
            if input[cursor..].starts_with("<!--") {
                cursor = copy_or_drop_comment(input, cursor, &mut out)?;
                continue;
            }
            if input[cursor..].starts_with("<!") || input[cursor..].starts_with("<?") {
                let end = find_declaration_end(input, cursor + 2)?;
                push_compact_tag(input, cursor, end, &mut out);
                cursor = end + 1;
                continue;
            }
            if input[cursor..].starts_with("</") {
                let end = find_tag_end(input, cursor + 2)?;
                push_compact_tag(input, cursor, end, &mut out);
                cursor = end + 1;
                continue;
            }
            if bytes.get(cursor + 1).is_some_and(u8::is_ascii_alphabetic) {
                let name_end = tag_name_end(input, cursor + 1);
                let name = &input[cursor + 1..name_end];
                let end = find_tag_end(input, cursor + 1)?;
                push_compact_tag(input, cursor, end, &mut out);
                cursor = end + 1;
                if let Some(preserved) = preserved_name(name) {
                    let (close_start, close_end) = find_raw_close(input, cursor, preserved)?;
                    out.push_str(&input[cursor..close_start]);
                    push_compact_tag(input, close_start, close_end, &mut out);
                    cursor = close_end + 1;
                }
                continue;
            }
            out.push('<');
            cursor += 1;
            continue;
        }

        if is_html_whitespace(byte) {
            while cursor < bytes.len() && is_html_whitespace(bytes[cursor]) {
                cursor += 1;
            }
            if !out.is_empty() && cursor < bytes.len() && !out.ends_with(' ') {
                out.push(' ');
            }
            continue;
        }

        let start = cursor;
        while cursor < bytes.len() && !is_html_whitespace(bytes[cursor]) && bytes[cursor] != b'<' {
            cursor += 1;
        }
        out.push_str(&input[start..cursor]);
    }

    Ok(out)
}

fn push_compact_tag(input: &str, start: usize, end: usize, out: &mut String) {
    let bytes = input.as_bytes();
    let mut cursor = start;
    let mut segment = start;
    let mut quote = None;
    while cursor <= end {
        let byte = bytes[cursor];
        match quote {
            Some(active) => {
                if byte == active {
                    quote = None;
                }
                cursor += 1;
            }
            None if byte == b'"' || byte == b'\'' => {
                quote = Some(byte);
                cursor += 1;
            }
            None if is_html_whitespace(byte) => {
                out.push_str(&input[segment..cursor]);
                let mut after = cursor + 1;
                while after <= end && is_html_whitespace(bytes[after]) {
                    after += 1;
                }
                let next = bytes.get(after).copied().unwrap_or(b'>');
                let before_close =
                    next == b'>' || (next == b'/' && bytes.get(after + 1) == Some(&b'>'));
                if !before_close && !out.ends_with(' ') && !out.ends_with('<') {
                    out.push(' ');
                }
                cursor = after;
                segment = after;
            }
            None => cursor += 1,
        }
    }
    out.push_str(&input[segment..=end]);
}

fn copy_or_drop_comment(input: &str, start: usize, out: &mut String) -> Result<usize, MinifyError> {
    let body_start = start + 4;
    let Some(relative_end) = input[body_start..].find("-->") else {
        return Err(MinifyError::UnterminatedComment);
    };
    let body_end = body_start + relative_end;
    let body = &input[body_start..body_end];
    let trimmed = body.trim_start_matches([' ', '\t', '\n', '\r', '\u{000c}']);
    if trimmed.starts_with("[if") || trimmed.starts_with("<![endif") {
        out.push_str(&input[start..body_end + 3]);
    }
    Ok(body_end + 3)
}

fn find_declaration_end(input: &str, start: usize) -> Result<usize, MinifyError> {
    let bytes = input.as_bytes();
    let mut cursor = start;
    let mut quote = None;
    let mut brackets = 0usize;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        match quote {
            Some(active) => {
                if byte == active {
                    quote = None;
                }
            }
            None => match byte {
                b'"' | b'\'' => quote = Some(byte),
                b'[' => brackets = brackets.saturating_add(1),
                b']' => brackets = brackets.saturating_sub(1),
                b'>' if brackets == 0 => return Ok(cursor),
                _ => {}
            },
        }
        cursor += 1;
    }
    Err(MinifyError::UnterminatedTag)
}

fn find_tag_end(input: &str, start: usize) -> Result<usize, MinifyError> {
    let bytes = input.as_bytes();
    let mut cursor = start;
    let mut quote = None;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        match quote {
            Some(active) => {
                if byte == active {
                    quote = None;
                }
            }
            None => match byte {
                b'"' | b'\'' => quote = Some(byte),
                b'>' => return Ok(cursor),
                _ => {}
            },
        }
        cursor += 1;
    }
    Err(MinifyError::UnterminatedTag)
}

fn tag_name_end(input: &str, start: usize) -> usize {
    let bytes = input.as_bytes();
    let mut cursor = start;
    while cursor < bytes.len()
        && !matches!(
            bytes[cursor],
            b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r' | 0x0c
        )
    {
        cursor += 1;
    }
    cursor
}

fn preserved_name(name: &str) -> Option<&'static str> {
    PRESERVED
        .iter()
        .copied()
        .find(|candidate| name.eq_ignore_ascii_case(candidate))
}

fn find_raw_close(
    input: &str,
    from: usize,
    name: &'static str,
) -> Result<(usize, usize), MinifyError> {
    let bytes = input.as_bytes();
    let needle = name.as_bytes();
    let mut cursor = from;
    while cursor + needle.len() + 2 <= bytes.len() {
        if bytes[cursor] == b'<'
            && bytes.get(cursor + 1) == Some(&b'/')
            && bytes[cursor + 2..cursor + 2 + needle.len()]
                .iter()
                .zip(needle)
                .all(|(left, right)| left.eq_ignore_ascii_case(right))
        {
            let after_name = cursor + 2 + needle.len();
            if after_name >= bytes.len()
                || is_html_whitespace(bytes[after_name])
                || matches!(bytes[after_name], b'>' | b'/')
            {
                let end = find_tag_end(input, after_name)?;
                return Ok((cursor, end));
            }
        }
        cursor += 1;
    }
    Err(MinifyError::UnterminatedElement(name))
}

const fn is_html_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0c)
}

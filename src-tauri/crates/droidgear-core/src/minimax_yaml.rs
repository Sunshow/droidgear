//! Surgical, lossless edits of a MiniMax config.yaml document.
//!
//! MiniMax Code owns <dataDir>/config.yaml and its managed model tree uses
//! YAML anchors/aliases (&ref / *ref) plus comments. Re-serializing the whole
//! document would drop both, so DroidGear only rewrites the parts it manages:
//!
//! * one entry of the top-level custom_provider mapping
//! * the top-level runtime scalars (defaultModel, defaultModelVariant,
//!   permissionMode, minimaxModelSource)
//!
//! Every other line is copied verbatim. Each edit is verified by re-parsing the
//! result and comparing every untouched top-level key and every untouched
//! provider entry against the original document; a mismatch aborts the write.
//!
//! The managed provider: tree and minimax_api are never written.

use serde_norway::{Mapping, Value};

/// A YAML value DroidGear is allowed to write.
///
/// Scalars are emitted deterministically: strings are always double-quoted, so
/// model ids containing a slash and effort options such as off / on stay
/// unambiguous. null is only emitted for values that came from preserved
/// unknown keys - managed optional fields are omitted instead.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Seq(Vec<Node>),
    Map(Vec<(String, Node)>),
}

impl Node {
    /// Convert a preserved unknown value (from serde_json::Value) into a
    /// writable node, keeping object key order.
    pub fn from_json(value: &serde_json::Value) -> Self {
        match value {
            serde_json::Value::Null => Node::Null,
            serde_json::Value::Bool(flag) => Node::Bool(*flag),
            serde_json::Value::Number(number) => {
                if let Some(int) = number.as_i64() {
                    Node::Int(int)
                } else if let Some(unsigned) = number.as_u64() {
                    Node::Int(i64::try_from(unsigned).unwrap_or(i64::MAX))
                } else {
                    Node::Float(number.as_f64().unwrap_or_default())
                }
            }
            serde_json::Value::String(text) => Node::Str(text.clone()),
            serde_json::Value::Array(items) => {
                Node::Seq(items.iter().map(Node::from_json).collect())
            }
            serde_json::Value::Object(entries) => Node::Map(
                entries
                    .iter()
                    .map(|(key, value)| (key.clone(), Node::from_json(value)))
                    .collect(),
            ),
        }
    }
}

/// Which child of the managed parent mapping an edit touched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildEdit<'a> {
    /// No child was edited (the parent mapping is compared in full).
    None,
    /// The child was created or replaced.
    Upsert(&'a str),
    /// The child was removed.
    Remove(&'a str),
}

/// A config.yaml document kept as lines so untouched text survives verbatim.
#[derive(Debug, Clone)]
pub struct Document {
    lines: Vec<String>,
    eol: &'static str,
    trailing_newline: bool,
}

impl Document {
    pub fn parse(text: &str) -> Self {
        let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let trailing_newline = text.is_empty() || text.ends_with('\n');
        let mut lines: Vec<String> = if text.is_empty() {
            Vec::new()
        } else {
            text.split('\n')
                .map(|line| line.strip_suffix('\r').unwrap_or(line).to_string())
                .collect()
        };
        if trailing_newline && !lines.is_empty() {
            lines.pop();
        }
        Self {
            lines,
            eol,
            trailing_newline,
        }
    }

    pub fn render(&self) -> String {
        if self.lines.is_empty() {
            return String::new();
        }
        let mut out = self.lines.join(self.eol);
        if self.trailing_newline {
            out.push_str(self.eol);
        }
        out
    }

    fn append_lines(&mut self, new_lines: &[String]) {
        if !self.lines.is_empty()
            && !self
                .lines
                .last()
                .map(|line| line.trim().is_empty())
                .unwrap_or(true)
        {
            self.lines.push(String::new());
        }
        self.lines.extend(new_lines.iter().cloned());
        self.trailing_newline = true;
    }
}

#[derive(Debug, Clone)]
struct Span {
    key: String,
    start: usize,
    end: usize,
}

fn leading_spaces(line: &str) -> usize {
    line.chars().take_while(|ch| *ch == ' ').count()
}

fn is_document_marker(line: &str) -> bool {
    line == "---" || line.starts_with("--- ") || line == "..."
}

/// Net change in flow-collection depth contributed by one line.
///
/// Used so a key-looking line inside a multi-line flow mapping is not mistaken
/// for a top-level key.
fn flow_delta(line: &str) -> i32 {
    let mut depth = 0i32;
    let mut in_single = false;
    let mut in_double = false;
    let mut prev_space = true;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_single {
            if ch == '\'' {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                } else {
                    in_single = false;
                }
            }
            prev_space = false;
            continue;
        }
        if in_double {
            if ch == '\\' {
                chars.next();
            } else if ch == '"' {
                in_double = false;
            }
            prev_space = false;
            continue;
        }
        match ch {
            '\'' => {
                in_single = true;
                prev_space = false;
            }
            '"' => {
                in_double = true;
                prev_space = false;
            }
            '#' if prev_space => break,
            '{' | '[' => {
                depth += 1;
                prev_space = false;
            }
            '}' | ']' => {
                depth -= 1;
                prev_space = false;
            }
            ' ' | '\t' => prev_space = true,
            _ => prev_space = false,
        }
    }
    depth
}

fn parse_top_key(line: &str) -> Option<String> {
    let first = line.chars().next()?;
    if !(first.is_ascii_alphanumeric() || first == '_') {
        return None;
    }
    let colon = line.find(':')?;
    let key = &line[..colon];
    if key.is_empty()
        || !key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.')
    {
        return None;
    }
    let rest = &line[colon + 1..];
    if !(rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t')) {
        return None;
    }
    Some(key.to_string())
}

fn scan_top_level(lines: &[String]) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let mut depth = 0i32;
    let mut current: Option<(String, usize)> = None;
    for (index, line) in lines.iter().enumerate() {
        if depth == 0 {
            if let Some(key) = parse_top_key(line) {
                if let Some((prev_key, prev_start)) = current.take() {
                    spans.push(Span {
                        key: prev_key,
                        start: prev_start,
                        end: index,
                    });
                }
                current = Some((key, index));
            } else if is_document_marker(line) {
                if let Some((prev_key, prev_start)) = current.take() {
                    spans.push(Span {
                        key: prev_key,
                        start: prev_start,
                        end: index,
                    });
                }
            }
        }
        depth += flow_delta(line);
        if depth < 0 {
            depth = 0;
        }
    }
    if let Some((key, start)) = current.take() {
        spans.push(Span {
            key,
            start,
            end: lines.len(),
        });
    }
    spans
}

fn find_span(spans: &[Span], key: &str) -> Result<Option<Span>, String> {
    let matches: Vec<&Span> = spans.iter().filter(|span| span.key == key).collect();
    match matches.len() {
        0 => Ok(None),
        1 => Ok(Some(matches[0].clone())),
        _ => Err(format!(
            "config.yaml 中存在重复的顶层键 {key}，DroidGear 无法安全改写，请手动编辑"
        )),
    }
}

/// Refuse documents whose document markers make appending unsafe.
fn ensure_appendable(doc: &Document) -> Result<(), String> {
    for (index, line) in doc.lines.iter().enumerate() {
        if line == "..." || (index > 0 && (line == "---" || line.starts_with("--- "))) {
            return Err(
                "config.yaml 含文档分隔标记，DroidGear 无法安全改写，请手动编辑".to_string(),
            );
        }
    }
    Ok(())
}

fn ensure_single_line_value(doc: &Document, span: &Span) -> Result<(), String> {
    for line in &doc.lines[span.start + 1..span.end] {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        return Err(format!(
            "{} 在 config.yaml 中是多行值，DroidGear 无法安全改写，请手动编辑",
            span.key
        ));
    }
    Ok(())
}

/// Set or remove a top-level scalar key.
pub fn set_top_scalar(doc: &mut Document, key: &str, value: Option<&str>) -> Result<(), String> {
    ensure_appendable(doc)?;
    let spans = scan_top_level(&doc.lines);
    match find_span(&spans, key)? {
        Some(span) => {
            ensure_single_line_value(doc, &span)?;
            match value {
                Some(text) => doc.lines[span.start] = format!("{key}: {}", quote(text)),
                None => {
                    doc.lines.remove(span.start);
                }
            }
        }
        None => {
            if let Some(text) = value {
                doc.append_lines(&[format!("{key}: {}", quote(text))]);
            }
        }
    }
    Ok(())
}

fn parse_double_quoted(text: &str) -> Option<(String, &str)> {
    let mut out = String::new();
    let mut chars = text.char_indices();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '"' => return Some((out, &text[index + 1..])),
            '\\' => {
                let (_, escaped) = chars.next()?;
                out.push(match escaped {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    '0' => '\0',
                    other => other,
                });
            }
            other => out.push(other),
        }
    }
    None
}

fn parse_single_quoted(text: &str) -> Option<(String, &str)> {
    let mut out = String::new();
    let mut chars = text.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '\'' {
            if chars.peek().map(|(_, next)| *next) == Some('\'') {
                chars.next();
                out.push('\'');
                continue;
            }
            return Some((out, &text[index + 1..]));
        }
        out.push(ch);
    }
    None
}

fn parse_child_key(trimmed: &str) -> Option<String> {
    if let Some(rest) = trimmed.strip_prefix('"') {
        let (key, remainder) = parse_double_quoted(rest)?;
        return remainder.starts_with(':').then_some(key);
    }
    if let Some(rest) = trimmed.strip_prefix('\'') {
        let (key, remainder) = parse_single_quoted(rest)?;
        return remainder.starts_with(':').then_some(key);
    }
    let colon = trimmed.find(':')?;
    let key = &trimmed[..colon];
    if key.is_empty() {
        return None;
    }
    let rest = &trimmed[colon + 1..];
    if !(rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t')) {
        return None;
    }
    if !key
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.' || ch == '/')
    {
        return None;
    }
    Some(key.to_string())
}

fn child_indent(doc: &Document, start: usize, end: usize) -> Option<usize> {
    for line in &doc.lines[start + 1..end] {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = leading_spaces(line);
        if indent == 0 {
            return None;
        }
        return Some(indent);
    }
    None
}

fn scan_children(
    doc: &Document,
    start: usize,
    end: usize,
    indent: usize,
    parent: &str,
) -> Result<Vec<Span>, String> {
    let mut spans: Vec<Span> = Vec::new();
    let mut current: Option<(String, usize)> = None;
    for (index, line) in doc.lines.iter().enumerate().take(end).skip(start + 1) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let line_indent = leading_spaces(line);
        if line_indent > indent {
            continue;
        }
        if line_indent == indent {
            if trimmed == "-" || trimmed.starts_with("- ") {
                return Err(format!(
                    "{parent} 使用了序列写法，DroidGear 无法安全改写，请手动编辑 config.yaml"
                ));
            }
            let key = parse_child_key(trimmed).ok_or_else(|| {
                format!("无法解析 {parent} 条目：{trimmed}，请手动编辑 config.yaml")
            })?;
            if let Some((prev_key, prev_start)) = current.take() {
                spans.push(Span {
                    key: prev_key,
                    start: prev_start,
                    end: index,
                });
            }
            current = Some((key, index));
            continue;
        }
        if let Some((prev_key, prev_start)) = current.take() {
            spans.push(Span {
                key: prev_key,
                start: prev_start,
                end: index,
            });
        }
    }
    if let Some((key, child_start)) = current.take() {
        spans.push(Span {
            key,
            start: child_start,
            end,
        });
    }
    // Trailing blank and comment lines stay outside the entry so replacing or
    // deleting it never removes a comment that documents the next entry.
    for span in spans.iter_mut() {
        let mut trimmed_end = span.end;
        while trimmed_end > span.start + 1 {
            let trimmed = doc.lines[trimmed_end - 1].trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                trimmed_end -= 1;
            } else {
                break;
            }
        }
        span.end = trimmed_end;
    }
    Ok(spans)
}

fn ensure_block_mapping_header(
    doc: &Document,
    header_index: usize,
    parent: &str,
) -> Result<(), String> {
    let line = &doc.lines[header_index];
    let colon = line
        .find(':')
        .ok_or_else(|| format!("无法解析 {parent} 行，请手动编辑 config.yaml"))?;
    let rest = line[colon + 1..].trim();
    if rest.is_empty() || rest.starts_with('#') {
        return Ok(());
    }
    Err(format!(
        "{parent} 使用了内联或流式写法，DroidGear 无法安全改写，请手动编辑 config.yaml"
    ))
}

fn indent_lines(lines: &[String], indent: usize) -> Vec<String> {
    let pad = " ".repeat(indent);
    lines
        .iter()
        .map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("{pad}{line}")
            }
        })
        .collect()
}

/// Create or replace one child entry of a top-level block mapping.
pub fn upsert_child(
    doc: &mut Document,
    parent: &str,
    child_key: &str,
    value: &Node,
) -> Result<(), String> {
    ensure_appendable(doc)?;
    let spans = scan_top_level(&doc.lines);
    let mut rendered = Vec::new();
    emit_key_value(child_key, value, 0, &mut rendered);
    match find_span(&spans, parent)? {
        Some(span) => {
            ensure_block_mapping_header(doc, span.start, parent)?;
            match child_indent(doc, span.start, span.end) {
                Some(indent) => {
                    let children = scan_children(doc, span.start, span.end, indent, parent)?;
                    let lines = indent_lines(&rendered, indent);
                    match children.iter().find(|child| child.key == child_key) {
                        Some(existing) => {
                            doc.lines.splice(existing.start..existing.end, lines);
                        }
                        None => {
                            let insert_at = children
                                .last()
                                .map(|child| child.end)
                                .unwrap_or(span.start + 1);
                            doc.lines.splice(insert_at..insert_at, lines);
                        }
                    }
                }
                None => {
                    let mut lines = vec![format!("{parent}:")];
                    lines.extend(indent_lines(&rendered, 2));
                    doc.lines.splice(span.start..span.start + 1, lines);
                }
            }
        }
        None => {
            let mut lines = vec![format!("{parent}:")];
            lines.extend(indent_lines(&rendered, 2));
            doc.append_lines(&lines);
        }
    }
    Ok(())
}

/// Remove one child entry of a top-level block mapping. Returns whether it
/// existed.
pub fn remove_child(doc: &mut Document, parent: &str, child_key: &str) -> Result<bool, String> {
    let spans = scan_top_level(&doc.lines);
    let Some(span) = find_span(&spans, parent)? else {
        return Ok(false);
    };
    ensure_block_mapping_header(doc, span.start, parent)?;
    let Some(indent) = child_indent(doc, span.start, span.end) else {
        return Ok(false);
    };
    let children = scan_children(doc, span.start, span.end, indent, parent)?;
    let Some(existing) = children.iter().find(|child| child.key == child_key) else {
        return Ok(false);
    };
    doc.lines.drain(existing.start..existing.end);
    Ok(true)
}

fn as_mapping(value: &Value) -> Mapping {
    value.as_mapping().cloned().unwrap_or_default()
}

/// Verify that an edit only touched what it declared to touch.
///
/// edited_top_keys lists the top-level keys the edit owns; every other
/// top-level key must be structurally identical. Inside parent, every child
/// except the one named by child_edit must be identical, and a removed child
/// must be gone.
pub fn verify_untouched(
    original: &str,
    updated: &str,
    edited_top_keys: &[&str],
    parent: &str,
    child_edit: ChildEdit<'_>,
) -> Result<(), String> {
    let before: Value = serde_norway::from_str(original)
        .map_err(|error| format!("原始 config.yaml 解析失败，已放弃写入：{error}"))?;
    let after: Value = serde_norway::from_str(updated)
        .map_err(|error| format!("改写后的 config.yaml 解析失败，已放弃写入：{error}"))?;
    let before_map = as_mapping(&before);
    let after_map = as_mapping(&after);

    for (key, value) in &before_map {
        let name = key.as_str().unwrap_or_default();
        if edited_top_keys.contains(&name) {
            continue;
        }
        match after_map.get(key) {
            Some(after_value) if after_value == value => {}
            Some(_) => {
                return Err(format!("改写会改变未托管的顶层键 {name}，已放弃写入"));
            }
            None => {
                return Err(format!("改写会丢失未托管的顶层键 {name}，已放弃写入"));
            }
        }
    }
    for (key, _) in &after_map {
        let name = key.as_str().unwrap_or_default();
        if edited_top_keys.contains(&name) {
            continue;
        }
        if before_map.get(key).is_none() {
            return Err(format!("改写会新增未托管的顶层键 {name}，已放弃写入"));
        }
    }

    let parent_key = Value::String(parent.to_string());
    let before_children = before_map.get(&parent_key).map(as_mapping);
    let after_children = after_map.get(&parent_key).map(as_mapping);
    let edited_child = match child_edit {
        ChildEdit::None => None,
        ChildEdit::Upsert(name) | ChildEdit::Remove(name) => Some(name),
    };

    if let Some(before_children) = &before_children {
        for (key, value) in before_children {
            let name = key.as_str().unwrap_or_default();
            if edited_child == Some(name) {
                continue;
            }
            let unchanged = after_children
                .as_ref()
                .and_then(|children| children.get(key))
                .is_some_and(|after_value| after_value == value);
            if !unchanged {
                return Err(format!(
                    "改写会改变未托管的 {parent} 条目 {name}，已放弃写入"
                ));
            }
        }
    }
    if let Some(after_children) = &after_children {
        for (key, _) in after_children {
            let name = key.as_str().unwrap_or_default();
            if edited_child == Some(name) {
                continue;
            }
            let existed = before_children
                .as_ref()
                .is_some_and(|children| children.contains_key(key));
            if !existed {
                return Err(format!(
                    "改写会新增未托管的 {parent} 条目 {name}，已放弃写入"
                ));
            }
        }
    }
    if let ChildEdit::Remove(name) = child_edit {
        let still_there = after_children
            .as_ref()
            .is_some_and(|children| children.contains_key(Value::String(name.to_string())));
        if still_there {
            return Err(format!(
                "删除 {parent} 条目 {name} 后它仍然存在，已放弃写入"
            ));
        }
    }
    Ok(())
}

fn is_reserved_scalar(key: &str) -> bool {
    matches!(
        key.to_ascii_lowercase().as_str(),
        "true" | "false" | "null" | "yes" | "no" | "on" | "off" | "y" | "n" | "~"
    )
}

fn is_plain_key(key: &str) -> bool {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphanumeric() || first == '_' => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.')
}

fn render_key(key: &str) -> String {
    if is_plain_key(key) && !is_reserved_scalar(key) {
        key.to_string()
    } else {
        quote(key)
    }
}

/// Quote a string as a YAML double-quoted scalar.
///
/// JSON string escaping is a subset of YAML double-quoted escaping, so the
/// serializer is reused instead of hand-rolling escapes.
pub fn quote(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| {
        let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{escaped}\"")
    })
}

fn render_float(value: f64) -> String {
    if value.is_nan() {
        return ".nan".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { ".inf" } else { "-.inf" }.to_string();
    }
    let rendered = format!("{value}");
    if rendered.contains(['.', 'e', 'E']) {
        rendered
    } else {
        format!("{rendered}.0")
    }
}

fn render_scalar(node: &Node) -> String {
    match node {
        Node::Null => "null".to_string(),
        Node::Bool(true) => "true".to_string(),
        Node::Bool(false) => "false".to_string(),
        Node::Int(value) => value.to_string(),
        Node::Float(value) => render_float(*value),
        Node::Str(value) => quote(value),
        Node::Seq(_) => "[]".to_string(),
        Node::Map(_) => "{}".to_string(),
    }
}

fn emit_key_value(key: &str, value: &Node, indent: usize, out: &mut Vec<String>) {
    let pad = " ".repeat(indent);
    let rendered_key = render_key(key);
    match value {
        Node::Map(entries) if !entries.is_empty() => {
            out.push(format!("{pad}{rendered_key}:"));
            emit_map(entries, indent + 2, out);
        }
        Node::Seq(items) if !items.is_empty() => {
            out.push(format!("{pad}{rendered_key}:"));
            emit_seq(items, indent + 2, out);
        }
        Node::Map(_) => out.push(format!("{pad}{rendered_key}: {{}}")),
        Node::Seq(_) => out.push(format!("{pad}{rendered_key}: []")),
        scalar => out.push(format!("{pad}{rendered_key}: {}", render_scalar(scalar))),
    }
}

fn emit_map(entries: &[(String, Node)], indent: usize, out: &mut Vec<String>) {
    for (key, value) in entries {
        emit_key_value(key, value, indent, out);
    }
}

fn emit_seq(items: &[Node], indent: usize, out: &mut Vec<String>) {
    let pad = " ".repeat(indent);
    for item in items {
        let mut nested = Vec::new();
        match item {
            Node::Map(entries) if !entries.is_empty() => emit_map(entries, indent + 2, &mut nested),
            Node::Seq(inner) if !inner.is_empty() => emit_seq(inner, indent + 2, &mut nested),
            other => {
                out.push(format!("{pad}- {}", render_scalar(other)));
                continue;
            }
        }
        let mut iter = nested.into_iter();
        if let Some(first) = iter.next() {
            out.push(format!("{pad}- {}", first.trim_start()));
        }
        out.extend(iter);
    }
}

/// Render a node as standalone YAML lines at indent 0.
pub fn render_node(node: &Node) -> Vec<String> {
    let mut out = Vec::new();
    match node {
        Node::Map(entries) if !entries.is_empty() => emit_map(entries, 0, &mut out),
        Node::Seq(items) if !items.is_empty() => emit_seq(items, 0, &mut out),
        scalar => out.push(render_scalar(scalar)),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"# top comment
logLevel: info
provider:
  minimax:
    name: MiniMax
    models:
      MiniMax-M3:
        capabilities: &ref_0
          support_files_api: true
      MiniMax-M4:
        capabilities: *ref_0
defaultModel: minimax/MiniMax-M4
dataContribution:
  enabled: false
"#;

    fn provider_node() -> Node {
        Node::Map(vec![
            ("name".to_string(), Node::Str("My Gateway".to_string())),
            ("kind".to_string(), Node::Str("custom".to_string())),
            ("enabled".to_string(), Node::Bool(true)),
            (
                "api".to_string(),
                Node::Str("openai-completions".to_string()),
            ),
            (
                "options".to_string(),
                Node::Map(vec![
                    (
                        "baseURL".to_string(),
                        Node::Str("https://example.invalid/v1".to_string()),
                    ),
                    ("apiKey".to_string(), Node::Str("sk-test".to_string())),
                ]),
            ),
            (
                "models".to_string(),
                Node::Map(vec![(
                    "vendor/model-id".to_string(),
                    Node::Map(vec![
                        ("name".to_string(), Node::Str("My Model".to_string())),
                        (
                            "thinking".to_string(),
                            Node::Map(vec![(
                                "effortOptions".to_string(),
                                Node::Seq(vec![
                                    Node::Str("off".to_string()),
                                    Node::Str("on".to_string()),
                                ]),
                            )]),
                        ),
                    ]),
                )]),
            ),
        ])
    }

    #[test]
    fn upsert_child_keeps_anchors_comments_and_other_keys() {
        let mut doc = Document::parse(SAMPLE);
        upsert_child(&mut doc, "custom_provider", "my-gateway", &provider_node()).unwrap();
        let updated = doc.render();

        assert!(updated.contains("# top comment"));
        assert!(updated.contains("capabilities: &ref_0"));
        assert!(updated.contains("capabilities: *ref_0"));
        assert!(updated.contains("defaultModel: minimax/MiniMax-M4"));
        assert!(updated.contains("  my-gateway:"));
        assert!(updated.contains("      \"vendor/model-id\":"));
        assert!(updated.contains("        - \"off\""));
        verify_untouched(
            SAMPLE,
            &updated,
            &["custom_provider"],
            "custom_provider",
            ChildEdit::Upsert("my-gateway"),
        )
        .unwrap();
    }

    #[test]
    fn upsert_child_replaces_only_the_named_entry() {
        let with_first = {
            let mut doc = Document::parse(SAMPLE);
            upsert_child(&mut doc, "custom_provider", "first", &provider_node()).unwrap();
            upsert_child(&mut doc, "custom_provider", "second", &provider_node()).unwrap();
            doc.render()
        };
        let mut doc = Document::parse(&with_first);
        let replacement = Node::Map(vec![("name".to_string(), Node::Str("Renamed".to_string()))]);
        upsert_child(&mut doc, "custom_provider", "first", &replacement).unwrap();
        let updated = doc.render();

        assert!(updated.contains("name: \"Renamed\""));
        assert!(updated.contains("  second:"));
        assert_eq!(updated.matches("My Gateway").count(), 1);
        verify_untouched(
            &with_first,
            &updated,
            &["custom_provider"],
            "custom_provider",
            ChildEdit::Upsert("first"),
        )
        .unwrap();
    }

    #[test]
    fn remove_child_keeps_sibling_entries_and_comments() {
        let with_two = {
            let mut doc = Document::parse(SAMPLE);
            upsert_child(&mut doc, "custom_provider", "first", &provider_node()).unwrap();
            upsert_child(&mut doc, "custom_provider", "second", &provider_node()).unwrap();
            doc.render()
        };
        let mut doc = Document::parse(&with_two);
        assert!(remove_child(&mut doc, "custom_provider", "first").unwrap());
        let updated = doc.render();

        assert!(!updated.contains("  first:"));
        assert!(updated.contains("  second:"));
        verify_untouched(
            &with_two,
            &updated,
            &["custom_provider"],
            "custom_provider",
            ChildEdit::Remove("first"),
        )
        .unwrap();
    }

    #[test]
    fn set_top_scalar_replaces_and_appends() {
        let mut doc = Document::parse(SAMPLE);
        set_top_scalar(&mut doc, "permissionMode", Some("auto")).unwrap();
        set_top_scalar(&mut doc, "defaultModel", Some("minimax/MiniMax-M3")).unwrap();
        let updated = doc.render();

        assert!(updated.contains("permissionMode: \"auto\""));
        assert!(updated.contains("defaultModel: \"minimax/MiniMax-M3\""));
        assert!(!updated.contains("defaultModel: minimax/MiniMax-M4"));
        verify_untouched(
            SAMPLE,
            &updated,
            &["permissionMode", "defaultModel"],
            "custom_provider",
            ChildEdit::None,
        )
        .unwrap();
    }

    #[test]
    fn set_top_scalar_removes_key() {
        let mut doc = Document::parse(SAMPLE);
        set_top_scalar(&mut doc, "defaultModel", None).unwrap();
        let updated = doc.render();
        assert!(!updated.contains("defaultModel"));
        verify_untouched(
            SAMPLE,
            &updated,
            &["defaultModel"],
            "custom_provider",
            ChildEdit::None,
        )
        .unwrap();
    }

    #[test]
    fn verify_detects_damage_to_untouched_keys() {
        let damaged = SAMPLE.replace("logLevel: info", "logLevel: debug");
        let error = verify_untouched(
            SAMPLE,
            &damaged,
            &["custom_provider"],
            "custom_provider",
            ChildEdit::None,
        )
        .unwrap_err();
        assert!(error.contains("logLevel"));
    }

    #[test]
    fn flow_style_parent_is_rejected() {
        let text = "custom_provider: {my-gateway: {name: x}}\n";
        let mut doc = Document::parse(text);
        let error =
            upsert_child(&mut doc, "custom_provider", "other", &provider_node()).unwrap_err();
        assert!(error.contains("内联或流式"));
    }

    #[test]
    fn multi_line_runtime_value_is_rejected() {
        let text = "defaultModel: >-\n  minimax/MiniMax-M4\n";
        let mut doc = Document::parse(text);
        let error = set_top_scalar(&mut doc, "defaultModel", Some("x")).unwrap_err();
        assert!(error.contains("多行值"));
    }

    #[test]
    fn keys_inside_flow_collections_are_not_top_level() {
        let text = "root: {\ninner: 1\n}\ncustom_provider:\n  a:\n    name: x\n";
        let spans = scan_top_level(&Document::parse(text).lines);
        let keys: Vec<&str> = spans.iter().map(|span| span.key.as_str()).collect();
        assert_eq!(keys, vec!["root", "custom_provider"]);
    }

    #[test]
    fn crlf_documents_round_trip() {
        let text = "logLevel: info\r\ndefaultModel: a\r\n";
        let mut doc = Document::parse(text);
        set_top_scalar(&mut doc, "permissionMode", Some("auto")).unwrap();
        let updated = doc.render();
        assert!(updated.contains("\r\n"));
        assert!(updated.ends_with("\r\n"));
    }

    #[test]
    fn quoting_escapes_control_characters_and_quotes() {
        assert_eq!(quote("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(quote("line\nbreak"), "\"line\\nbreak\"");
    }
}

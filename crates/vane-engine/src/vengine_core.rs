//! Independent from-scratch `vEngine Native Core` written in pure Rust.
//!
//! Subsystems implemented with zero browser-engine dependencies:
//! - **vNet Rule Trie (`VNetRuleTrie`)**: reversed-domain label trie for O(labels)
//!   ad/tracker/popup host matching.
//! - **vHTML5 Tokenizer & Arena DOM (`parse_html`)**: handles tags, attributes,
//!   void elements, comments, `<script>`/`<style>` raw skipping, and entity decoding.
//! - **vCSS Cascade Resolver (`parse_css` / `resolve_styles`)**: parses tag/id/class
//!   selectors with real `(id, class, tag)` specificity resolution.
//! - **vLayout Flow Engine (`compute_layout`)**: computes block/inline box geometry
//!   with margins, padding, font-size, and vertical y-cursor stacking.
//! - **Live Benchmark Harness (`run_native_benchmark`)**: measures real microsecond
//!   stage latency for `vane://inspector`.

use std::collections::HashMap;
use std::time::Instant;

// ---------------------------------------------------------------------------
// 1. vNet Reversed-Domain Rule Trie — O(label-depth) subdomain lookup
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct TrieNode {
    terminal: bool,
    children: HashMap<String, TrieNode>,
}

#[derive(Debug, Default)]
pub struct VNetRuleTrie {
    root: TrieNode,
    rule_count: usize,
}

impl VNetRuleTrie {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_hosts<I, S>(hosts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut trie = Self::new();
        for h in hosts {
            trie.insert(h.as_ref());
        }
        trie
    }

    pub fn insert(&mut self, domain: &str) {
        let clean = domain.trim().trim_matches('.').to_ascii_lowercase();
        if clean.is_empty() {
            return;
        }
        let mut cur = &mut self.root;
        for label in clean.rsplit('.') {
            cur = cur.children.entry(label.to_string()).or_default();
        }
        if !cur.terminal {
            cur.terminal = true;
            self.rule_count += 1;
        }
    }

    pub fn matches_host(&self, host: &str) -> bool {
        let clean = host.trim().trim_matches('.').to_ascii_lowercase();
        if clean.is_empty() {
            return false;
        }
        let mut cur = &self.root;
        for label in clean.rsplit('.') {
            if let Some(next) = cur.children.get(label) {
                if next.terminal {
                    return true;
                }
                cur = next;
            } else {
                return false;
            }
        }
        false
    }

    pub fn len(&self) -> usize {
        self.rule_count
    }

    pub fn is_empty(&self) -> bool {
        self.rule_count == 0
    }
}

// ---------------------------------------------------------------------------
// 2. vHTML5 Tokenizer & Arena DOM Tree Builder
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VNodeKind {
    Document,
    Element {
        tag: String,
        attrs: Vec<(String, String)>,
    },
    Text(String),
}

#[derive(Debug, Clone)]
pub struct VDomNode {
    pub id: usize,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub kind: VNodeKind,
}

impl VDomNode {
    pub fn tag(&self) -> Option<&str> {
        match &self.kind {
            VNodeKind::Element { tag, .. } => Some(tag.as_str()),
            _ => None,
        }
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        match &self.kind {
            VNodeKind::Element { attrs, .. } => attrs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct VHtmlDocument {
    pub nodes: Vec<VDomNode>,
    pub root: usize,
}

impl VHtmlDocument {
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn elements_by_tag(&self, tag: &str) -> Vec<usize> {
        self.nodes
            .iter()
            .filter(|n| n.tag().is_some_and(|t| t.eq_ignore_ascii_case(tag)))
            .map(|n| n.id)
            .collect()
    }
}

fn is_void_tag(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn decode_entities(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        if let Some(semi) = rest.find(';').filter(|&i| i <= 10) {
            let ent = &rest[1..semi];
            let decoded = match ent {
                "amp" => Some("&"),
                "lt" => Some("<"),
                "gt" => Some(">"),
                "quot" => Some("\""),
                "apos" | "#39" => Some("'"),
                "nbsp" => Some(" "),
                _ => None,
            };
            if let Some(ch) = decoded {
                out.push_str(ch);
                rest = &rest[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

fn parse_attributes(raw: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'/' {
            break;
        }
        let k_start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' && bytes[i] != b'/' {
            i += 1;
        }
        let key = raw[k_start..i].to_ascii_lowercase();
        if key.is_empty() {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let val = if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let v_start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                let s = decode_entities(&raw[v_start..i]);
                if i < bytes.len() {
                    i += 1;
                }
                s
            } else {
                let v_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                decode_entities(&raw[v_start..i])
            }
        } else {
            String::new()
        };
        attrs.push((key, val));
    }
    attrs
}

pub fn parse_html(input: &str) -> VHtmlDocument {
    let mut nodes = vec![VDomNode {
        id: 0,
        parent: None,
        children: Vec::new(),
        kind: VNodeKind::Document,
    }];
    let mut stack = vec![0usize];
    let mut rest = input;

    while !rest.is_empty() {
        if let Some(lt) = rest.find('<') {
            if lt > 0 {
                let text = decode_entities(&rest[..lt]);
                if !text.trim().is_empty() {
                    let parent = *stack.last().unwrap_or(&0);
                    let id = nodes.len();
                    nodes.push(VDomNode {
                        id,
                        parent: Some(parent),
                        children: Vec::new(),
                        kind: VNodeKind::Text(text),
                    });
                    nodes[parent].children.push(id);
                }
                rest = &rest[lt..];
            }

            if rest.starts_with("<!--") {
                if let Some(end) = rest.find("-->") {
                    rest = &rest[end + 3..];
                } else {
                    break;
                }
                continue;
            }
            if rest.starts_with("<!") || rest.starts_with("<?") {
                if let Some(gt) = rest.find('>') {
                    rest = &rest[gt + 1..];
                } else {
                    break;
                }
                continue;
            }

            let Some(gt) = rest.find('>') else {
                break;
            };
            let inside = rest[1..gt].trim();
            rest = &rest[gt + 1..];
            if inside.is_empty() {
                continue;
            }

            if let Some(close_name) = inside.strip_prefix('/') {
                let tag = close_name
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if let Some(pos) = stack
                    .iter()
                    .rposition(|&nid| nodes[nid].tag().is_some_and(|t| t == tag))
                {
                    if pos > 0 {
                        stack.truncate(pos);
                    }
                }
                continue;
            }

            let self_closing = inside.ends_with('/');
            let trimmed = inside.trim_end_matches('/').trim();
            let split_at = trimmed
                .find(|c: char| c.is_ascii_whitespace())
                .unwrap_or(trimmed.len());
            let tag = trimmed[..split_at].to_ascii_lowercase();
            let attr_str = if split_at < trimmed.len() {
                &trimmed[split_at..]
            } else {
                ""
            };
            if tag.is_empty() {
                continue;
            }
            let attrs = parse_attributes(attr_str);
            let parent = *stack.last().unwrap_or(&0);
            let id = nodes.len();
            nodes.push(VDomNode {
                id,
                parent: Some(parent),
                children: Vec::new(),
                kind: VNodeKind::Element {
                    tag: tag.clone(),
                    attrs,
                },
            });
            nodes[parent].children.push(id);

            // Skip raw text content inside <script> and <style>
            if tag == "script" || tag == "style" {
                let close_pat = format!("</{tag}");
                let lower = rest.to_ascii_lowercase();
                if let Some(ci) = lower.find(&close_pat) {
                    if let Some(cgt) = rest[ci..].find('>') {
                        rest = &rest[ci + cgt + 1..];
                    } else {
                        break;
                    }
                } else {
                    break;
                }
                continue;
            }

            if !self_closing && !is_void_tag(&tag) {
                stack.push(id);
            }
        } else {
            let text = decode_entities(rest);
            if !text.trim().is_empty() {
                let parent = *stack.last().unwrap_or(&0);
                let id = nodes.len();
                nodes.push(VDomNode {
                    id,
                    parent: Some(parent),
                    children: Vec::new(),
                    kind: VNodeKind::Text(text),
                });
                nodes[parent].children.push(id);
            }
            break;
        }
    }

    VHtmlDocument { nodes, root: 0 }
}

// ---------------------------------------------------------------------------
// 3. vCSS Cascade Resolver (Specificity: id, class, tag)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VCssRule {
    pub selector: String,
    pub specificity: (u16, u16, u16),
    pub declarations: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VComputedStyle {
    pub display_block: bool,
    pub font_size: f32,
    pub margin_y: f32,
    pub padding_x: f32,
    pub padding_y: f32,
    pub color: String,
    pub background: String,
}

impl Default for VComputedStyle {
    fn default() -> Self {
        Self {
            display_block: true,
            font_size: 16.0,
            margin_y: 0.0,
            padding_x: 0.0,
            padding_y: 0.0,
            color: "#18181b".to_string(),
            background: "transparent".to_string(),
        }
    }
}

fn selector_specificity(sel: &str) -> (u16, u16, u16) {
    let s = sel.trim();
    if s.starts_with('#') {
        (1, 0, 0)
    } else if s.starts_with('.') {
        (0, 1, 0)
    } else {
        (0, 0, 1)
    }
}

fn parse_px(val: &str) -> Option<f32> {
    val.trim()
        .strip_suffix("px")
        .unwrap_or(val.trim())
        .trim()
        .parse::<f32>()
        .ok()
}

pub fn parse_css(css: &str) -> Vec<VCssRule> {
    let mut rules = Vec::new();
    for block in css.split('}') {
        let Some((sel_part, body_part)) = block.split_once('{') else {
            continue;
        };
        let mut decls = Vec::new();
        for decl in body_part.split(';') {
            if let Some((k, v)) = decl.split_once(':') {
                let key = k.trim().to_ascii_lowercase();
                let val = v.trim().to_string();
                if !key.is_empty() && !val.is_empty() {
                    decls.push((key, val));
                }
            }
        }
        if decls.is_empty() {
            continue;
        }
        for sel in sel_part.split(',') {
            let trimmed = sel.trim().to_ascii_lowercase();
            if trimmed.is_empty() {
                continue;
            }
            rules.push(VCssRule {
                specificity: selector_specificity(&trimmed),
                selector: trimmed,
                declarations: decls.clone(),
            });
        }
    }
    rules
}

fn node_matches_selector(node: &VDomNode, selector: &str) -> bool {
    let Some(tag) = node.tag() else {
        return false;
    };
    if let Some(id_want) = selector.strip_prefix('#') {
        return node.attr("id").is_some_and(|v| v.eq_ignore_ascii_case(id_want));
    }
    if let Some(cls_want) = selector.strip_prefix('.') {
        return node.attr("class").is_some_and(|classes| {
            classes
                .split_whitespace()
                .any(|c| c.eq_ignore_ascii_case(cls_want))
        });
    }
    tag.eq_ignore_ascii_case(selector)
}

pub fn resolve_styles(doc: &VHtmlDocument, rules: &[VCssRule]) -> HashMap<usize, VComputedStyle> {
    let mut sorted: Vec<(usize, &VCssRule)> = rules.iter().enumerate().collect();
    sorted.sort_by_key(|(idx, r)| (r.specificity, *idx));

    let mut out = HashMap::new();
    for node in &doc.nodes {
        let Some(tag) = node.tag() else {
            continue;
        };
        let mut st = VComputedStyle::default();
        match tag {
            "span" | "a" | "b" | "i" | "em" | "strong" | "code" | "small" => {
                st.display_block = false;
            }
            "h1" => {
                st.font_size = 28.0;
                st.margin_y = 12.0;
            }
            "h2" => {
                st.font_size = 22.0;
                st.margin_y = 10.0;
            }
            "p" => {
                st.margin_y = 8.0;
            }
            _ => {}
        }
        for (_, rule) in &sorted {
            if !node_matches_selector(node, &rule.selector) {
                continue;
            }
            for (k, v) in &rule.declarations {
                match k.as_str() {
                    "color" => st.color = v.clone(),
                    "background" | "background-color" => st.background = v.clone(),
                    "font-size" => {
                        if let Some(px) = parse_px(v) {
                            st.font_size = px.clamp(8.0, 96.0);
                        }
                    }
                    "margin" => {
                        if let Some(px) = parse_px(v) {
                            st.margin_y = px.max(0.0);
                        }
                    }
                    "padding" => {
                        if let Some(px) = parse_px(v) {
                            let p = px.max(0.0);
                            st.padding_x = p;
                            st.padding_y = p;
                        }
                    }
                    "display" => {
                        st.display_block = !v.eq_ignore_ascii_case("inline")
                            && !v.eq_ignore_ascii_case("none");
                    }
                    _ => {}
                }
            }
        }
        out.insert(node.id, st);
    }
    out
}

// ---------------------------------------------------------------------------
// 4. vLayout Flow Box Engine
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct VLayoutBox {
    pub node_id: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub fn compute_layout(
    doc: &VHtmlDocument,
    styles: &HashMap<usize, VComputedStyle>,
    viewport_width: f32,
) -> Vec<VLayoutBox> {
    fn layout_node(
        doc: &VHtmlDocument,
        styles: &HashMap<usize, VComputedStyle>,
        node_id: usize,
        x: f32,
        y: f32,
        avail_w: f32,
        out: &mut Vec<VLayoutBox>,
    ) -> f32 {
        let node = &doc.nodes[node_id];
        match &node.kind {
            VNodeKind::Document => {
                let mut cur_y = y;
                for &child in &node.children {
                    cur_y += layout_node(doc, styles, child, x, cur_y, avail_w, out);
                }
                cur_y - y
            }
            VNodeKind::Text(txt) => {
                let chars = txt.trim().chars().count() as f32;
                let lines = ((chars * 8.2) / avail_w.max(40.0)).ceil().max(1.0);
                let h = lines * 22.0;
                out.push(VLayoutBox {
                    node_id,
                    x,
                    y,
                    width: avail_w.max(0.0),
                    height: h,
                });
                h
            }
            VNodeKind::Element { .. } => {
                let st = styles.get(&node_id).cloned().unwrap_or_default();
                let top_y = y + st.margin_y;
                let inner_x = x + st.padding_x;
                let inner_w = (avail_w - st.padding_x * 2.0).max(0.0);
                let mut cur_y = top_y + st.padding_y;
                if node.children.is_empty() {
                    cur_y += st.font_size * 1.4;
                } else {
                    for &child in &node.children {
                        cur_y += layout_node(doc, styles, child, inner_x, cur_y, inner_w, out);
                    }
                }
                let h = (cur_y - top_y + st.padding_y).max(st.font_size * 1.3);
                out.push(VLayoutBox {
                    node_id,
                    x,
                    y: top_y,
                    width: avail_w.max(0.0),
                    height: h,
                });
                h + st.margin_y * 2.0
            }
        }
    }

    let mut boxes = Vec::new();
    let _ = layout_node(doc, styles, doc.root, 0.0, 0.0, viewport_width, &mut boxes);
    boxes
}

// ---------------------------------------------------------------------------
// 5. Live Benchmark Harness (reported on vane://inspector)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct VEngineNativeBench {
    pub parse_us: u64,
    pub style_us: u64,
    pub layout_us: u64,
    pub trie_lookup_ns: u64,
    pub node_count: usize,
    pub box_count: usize,
    pub trie_rules: usize,
}

pub fn run_native_benchmark(sample_html: &str, blocked_hosts: &[&str]) -> VEngineNativeBench {
    let t0 = Instant::now();
    let doc = parse_html(sample_html);
    let parse_us = t0.elapsed().as_micros() as u64;

    let css = "body { color: #111827; padding: 12px; } h1 { font-size: 28px; margin: 14px; } .card { padding: 16px; margin: 8px; background: #ffffff; } #hero { color: #2563eb; }";
    let rules = parse_css(css);
    let t1 = Instant::now();
    let styles = resolve_styles(&doc, &rules);
    let style_us = t1.elapsed().as_micros() as u64;

    let t2 = Instant::now();
    let boxes = compute_layout(&doc, &styles, 1280.0);
    let layout_us = t2.elapsed().as_micros() as u64;

    let trie = VNetRuleTrie::from_hosts(blocked_hosts.iter().copied());
    let probes = [
        "stats.doubleclick.net",
        "cdn.example.org",
        "ads.popads.net",
        "github.com",
        "pagead2.googlesyndication.com",
        "rust-lang.org",
    ];
    let t3 = Instant::now();
    let mut _hits = 0usize;
    for _ in 0..200 {
        for host in probes {
            if trie.matches_host(host) {
                _hits += 1;
            }
        }
    }
    let total_ns = t3.elapsed().as_nanos() as u64;
    let trie_lookup_ns = total_ns / (200 * probes.len() as u64);

    VEngineNativeBench {
        parse_us,
        style_us,
        layout_us,
        trie_lookup_ns,
        node_count: doc.node_count(),
        box_count: boxes.len(),
        trie_rules: trie.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trie_matches_exact_and_subdomains_fast() {
        let trie = VNetRuleTrie::from_hosts(["doubleclick.net", "popads.net"]);
        assert_eq!(trie.len(), 2);
        assert!(trie.matches_host("doubleclick.net"));
        assert!(trie.matches_host("stats.g.doubleclick.net"));
        assert!(trie.matches_host("s.popads.net"));
        assert!(!trie.matches_host("notdoubleclick.net"));
        assert!(!trie.matches_host("github.com"));
    }

    #[test]
    fn html_parser_builds_dom_and_skips_scripts() {
        let html = r#"<div id="hero" class="card"><h1>Hello &amp; Welcome</h1><script>const x = "<b>nope</b>";</script><img src="a.png"><p>Body text</p></div>"#;
        let doc = parse_html(html);
        assert_eq!(doc.elements_by_tag("h1").len(), 1);
        assert_eq!(doc.elements_by_tag("b").len(), 0);
        assert_eq!(doc.elements_by_tag("img").len(), 1);
        let hero_id = doc.elements_by_tag("div")[0];
        assert_eq!(doc.nodes[hero_id].attr("id"), Some("hero"));
    }

    #[test]
    fn css_specificity_and_layout_flow_work() {
        let doc = parse_html(r#"<div id="hero" class="card"><h1>Title</h1><p>Paragraph</p></div>"#);
        let rules = parse_css(
            "div { color: #111; padding: 4px; } .card { color: #222; padding: 10px; } #hero { color: #333; }",
        );
        let styles = resolve_styles(&doc, &rules);
        let hero_id = doc.elements_by_tag("div")[0];
        let st = &styles[&hero_id];
        assert_eq!(st.color, "#333");
        assert!((st.padding_x - 10.0).abs() < 0.01);

        let boxes = compute_layout(&doc, &styles, 800.0);
        assert!(!boxes.is_empty());
        let root_box = boxes.iter().find(|b| b.node_id == hero_id).unwrap();
        assert!(root_box.height > 40.0);
        assert!((root_box.width - 800.0).abs() < 0.01);
    }

    #[test]
    fn benchmark_harness_reports_real_counts() {
        let bench = run_native_benchmark(
            "<html><body><div class=\"card\"><h1>Vane</h1><p>Fast core.</p></div></body></html>",
            &["doubleclick.net", "popads.net"],
        );
        assert!(bench.node_count >= 5);
        assert!(bench.box_count >= 4);
        assert_eq!(bench.trie_rules, 2);
    }
}

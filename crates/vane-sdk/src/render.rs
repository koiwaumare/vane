//! `vRenderM` display list builder & end-to-end pure-Rust page pipeline (`VaneSDK v0.2.0`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use url::Url;

use crate::css::{resolve_page_theme, resolve_tree_styles, VColor, VStyle};
use crate::dom::{parse_html, VHtmlTree, VNodeKind};
use crate::hydrate::{self, VCardItem, VMediaHero};
use crate::js::{self, VJsConsoleEntry};
use crate::media::{decode_image_rgba, VDecodedImage};
use crate::net::{VHttpMethod, VNetClient, VNetRequest};

const MAX_RENDER_BLOCKS: usize = 450;
const MAX_EXTERNAL_CSS: usize = 4;
const MAX_IMAGES_PER_PAGE: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VInlineSpan {
    pub text: String,
    pub href: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub color: Option<VColor>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VFormField {
    pub name: String,
    pub field_type: String,
    pub placeholder: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VRenderBlock {
    NavBar {
        links: Vec<(String, String)>,
    },
    MediaHero(VMediaHero),
    CardGrid {
        heading: Option<String>,
        cards: Vec<VCardItem>,
    },
    Heading {
        level: u8,
        text: String,
        color: Option<VColor>,
    },
    Paragraph {
        spans: Vec<VInlineSpan>,
        color: Option<VColor>,
        bg: Option<VColor>,
    },
    Image {
        url: String,
        alt: String,
        link_href: Option<String>,
        width_hint: Option<u32>,
        height_hint: Option<u32>,
    },
    Form {
        id: usize,
        action: String,
        method: VHttpMethod,
        fields: Vec<VFormField>,
        submit_label: String,
    },
    ListItem {
        ordered_idx: Option<usize>,
        spans: Vec<VInlineSpan>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Code(String),
    Quote(String),
    Divider,
}

#[derive(Debug, Clone)]
pub struct VRenderDocument {
    pub requested_url: String,
    pub final_url: String,
    pub status_code: u16,
    pub title: String,
    pub blocks: Vec<VRenderBlock>,
    pub images: HashMap<String, VDecodedImage>,
    pub page_bg: Option<VColor>,
    pub page_fg: Option<VColor>,
    pub dom_nodes: usize,
    pub css_rules: usize,
    pub layout_nodes: usize,
    pub stylesheets_loaded: usize,
    pub images_loaded: usize,
    pub hydration_source: Option<String>,
    pub js_scripts_run: usize,
    pub js_scripts_failed: usize,
    pub js_mutations: usize,
    pub js_us: u64,
    pub js_console: Vec<VJsConsoleEntry>,
    pub raw_html: String,
    pub fetch_ms: u64,
    pub parse_us: u64,
    pub css_us: u64,
    pub decompressed: bool,
    pub cookies_count: usize,
    pub error: Option<String>,
}

impl VRenderDocument {
    pub fn from_error(url: &str, msg: impl Into<String>, fetch_ms: u64) -> Self {
        Self {
            requested_url: url.to_string(),
            final_url: url.to_string(),
            status_code: 0,
            title: fallback_title(url),
            blocks: Vec::new(),
            images: HashMap::new(),
            page_bg: None,
            page_fg: None,
            dom_nodes: 0,
            css_rules: 0,
            layout_nodes: 0,
            stylesheets_loaded: 0,
            images_loaded: 0,
            hydration_source: None,
            js_scripts_run: 0,
            js_scripts_failed: 0,
            js_mutations: 0,
            js_us: 0,
            js_console: Vec::new(),
            raw_html: String::new(),
            fetch_ms,
            parse_us: 0,
            css_us: 0,
            decompressed: false,
            cookies_count: 0,
            error: Some(msg.into()),
        }
    }
}

fn fallback_title(url: &str) -> String {
    Url::parse(url.trim())
        .ok()
        .and_then(|u| u.host_str().map(|h| h.strip_prefix("www.").unwrap_or(h).to_string()))
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "vRenderM Native".to_string())
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn resolve_http_url(base: Option<&Url>, raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty()
        || t.starts_with('#')
        || t.to_ascii_lowercase().starts_with("javascript:")
        || t.to_ascii_lowercase().starts_with("data:")
        || t.to_ascii_lowercase().starts_with("mailto:")
    {
        return None;
    }
    let resolved = if let Some(b) = base {
        b.join(t).ok()?
    } else {
        Url::parse(t).ok()?
    };
    match resolved.scheme() {
        "http" | "https" => Some(resolved.into()),
        _ => None,
    }
}

#[derive(Clone, Default)]
struct InlineCtx {
    href: Option<String>,
    bold: bool,
    italic: bool,
    code: bool,
    color: Option<VColor>,
}

fn collect_inline_spans(
    tree: &VHtmlTree,
    styles: &HashMap<usize, VStyle>,
    node_id: usize,
    base: Option<&Url>,
    ctx: &InlineCtx,
    out: &mut Vec<VInlineSpan>,
    imgs_out: &mut Vec<VRenderBlock>,
) {
    let node = &tree.nodes[node_id];
    if let Some(st) = styles.get(&node_id) {
        if st.display_none {
            return;
        }
    }
    match &node.kind {
        VNodeKind::Text(t) => {
            let clean = collapse_ws(t);
            if !clean.is_empty() {
                if let Some(last) = out.last_mut() {
                    if last.href == ctx.href
                        && last.bold == ctx.bold
                        && last.italic == ctx.italic
                        && last.code == ctx.code
                        && last.color == ctx.color
                    {
                        last.text.push(' ');
                        last.text.push_str(&clean);
                        return;
                    }
                }
                out.push(VInlineSpan {
                    text: clean,
                    href: ctx.href.clone(),
                    bold: ctx.bold,
                    italic: ctx.italic,
                    code: ctx.code,
                    color: ctx.color,
                });
            }
        }
        VNodeKind::Element { tag, .. } => match tag.as_str() {
            "script" | "style" | "noscript" | "svg" | "template" => {}
            "br" => out.push(VInlineSpan {
                text: "\n".to_string(),
                href: None,
                bold: false,
                italic: false,
                code: false,
                color: None,
            }),
            "img" => {
                if let Some(src) = node.attr("src").and_then(|s| resolve_http_url(base, s)) {
                    imgs_out.push(VRenderBlock::Image {
                        url: src,
                        alt: node.attr("alt").unwrap_or("").trim().to_string(),
                        link_href: ctx.href.clone(),
                        width_hint: node.attr("width").and_then(|w| w.parse().ok()),
                        height_hint: node.attr("height").and_then(|h| h.parse().ok()),
                    });
                }
            }
            _ => {
                let mut next = ctx.clone();
                if let Some(st) = styles.get(&node_id) {
                    if let Some(c) = st.color {
                        next.color = Some(c);
                    }
                    if st.bold == Some(true) {
                        next.bold = true;
                    }
                    if st.italic == Some(true) {
                        next.italic = true;
                    }
                }
                match tag.as_str() {
                    "a" => {
                        if let Some(href) = node.attr("href").and_then(|h| resolve_http_url(base, h))
                        {
                            next.href = Some(href);
                        }
                    }
                    "b" | "strong" => next.bold = true,
                    "i" | "em" => next.italic = true,
                    "code" | "kbd" => next.code = true,
                    _ => {}
                }
                for &child in &node.children {
                    collect_inline_spans(tree, styles, child, base, &next, out, imgs_out);
                }
            }
        },
        VNodeKind::Document => {}
    }
}

fn collect_nav_links(
    tree: &VHtmlTree,
    styles: &HashMap<usize, VStyle>,
    node_id: usize,
    base: Option<&Url>,
    out: &mut Vec<(String, String)>,
) {
    if out.len() >= 14 {
        return;
    }
    let node = &tree.nodes[node_id];
    if styles.get(&node_id).is_some_and(|s| s.display_none) {
        return;
    }
    if node.tag() == Some("a") {
        if let Some(href) = node.attr("href").and_then(|h| resolve_http_url(base, h)) {
            let lbl = collapse_ws(&tree.inner_text(node_id));
            if !lbl.is_empty() && lbl.chars().count() <= 36 {
                if !out.iter().any(|(_, h)| h == &href) {
                    out.push((lbl, href));
                }
            }
        }
        return;
    }
    for &c in &node.children {
        collect_nav_links(tree, styles, c, base, out);
    }
}

fn extract_form(
    tree: &VHtmlTree,
    node_id: usize,
    base: Option<&Url>,
    form_id: usize,
) -> Option<VRenderBlock> {
    let node = &tree.nodes[node_id];
    let action_raw = node.attr("action").unwrap_or("");
    let action = resolve_http_url(base, action_raw)
        .or_else(|| base.map(|b| b.to_string()))
        .unwrap_or_default();
    if action.is_empty() {
        return None;
    }
    let method = if node
        .attr("method")
        .is_some_and(|m| m.eq_ignore_ascii_case("post"))
    {
        VHttpMethod::Post
    } else {
        VHttpMethod::Get
    };
    let mut fields = Vec::new();
    let mut submit_label = "Submit".to_string();

    fn walk(
        tree: &VHtmlTree,
        id: usize,
        fields: &mut Vec<VFormField>,
        submit_label: &mut String,
    ) {
        let n = &tree.nodes[id];
        match n.tag() {
            Some("input") => {
                let ft = n.attr("type").unwrap_or("text").to_ascii_lowercase();
                if ft == "submit" {
                    if let Some(v) = n.attr("value").filter(|v| !v.trim().is_empty()) {
                        *submit_label = v.trim().to_string();
                    }
                    return;
                }
                if matches!(ft.as_str(), "button" | "reset" | "image" | "file") {
                    return;
                }
                let name = n.attr("name").unwrap_or("").trim().to_string();
                if name.is_empty() {
                    return;
                }
                fields.push(VFormField {
                    name,
                    field_type: ft,
                    placeholder: n.attr("placeholder").unwrap_or("").to_string(),
                    value: n.attr("value").unwrap_or("").to_string(),
                });
            }
            Some("button") => {
                let bt = n.attr("type").unwrap_or("submit").to_ascii_lowercase();
                if bt == "submit" {
                    let lbl = collapse_ws(&tree.inner_text(id));
                    if !lbl.is_empty() && lbl.chars().count() <= 24 {
                        *submit_label = lbl;
                    }
                }
            }
            _ => {
                for &c in &n.children {
                    walk(tree, c, fields, submit_label);
                }
            }
        }
    }
    walk(tree, node_id, &mut fields, &mut submit_label);
    if fields.iter().all(|f| f.field_type == "hidden") {
        return None;
    }
    Some(VRenderBlock::Form {
        id: form_id,
        action,
        method,
        fields,
        submit_label,
    })
}

fn extract_table(tree: &VHtmlTree, node_id: usize) -> Option<VRenderBlock> {
    let mut headers = Vec::new();
    let mut rows = Vec::new();

    fn walk_rows(
        tree: &VHtmlTree,
        id: usize,
        headers: &mut Vec<String>,
        rows: &mut Vec<Vec<String>>,
    ) {
        if rows.len() >= 25 {
            return;
        }
        let n = &tree.nodes[id];
        if n.tag() == Some("tr") {
            let mut row = Vec::new();
            let mut is_hdr = false;
            for &c in &n.children {
                match tree.nodes[c].tag() {
                    Some("th") => {
                        is_hdr = true;
                        row.push(collapse_ws(&tree.inner_text(c)));
                    }
                    Some("td") => row.push(collapse_ws(&tree.inner_text(c))),
                    _ => {}
                }
            }
            if !row.is_empty() {
                if is_hdr && headers.is_empty() {
                    *headers = row;
                } else {
                    rows.push(row);
                }
            }
            return;
        }
        for &c in &n.children {
            walk_rows(tree, c, headers, rows);
        }
    }
    walk_rows(tree, node_id, &mut headers, &mut rows);
    if headers.is_empty() && rows.is_empty() {
        None
    } else {
        Some(VRenderBlock::Table { headers, rows })
    }
}

fn build_blocks(
    tree: &VHtmlTree,
    styles: &HashMap<usize, VStyle>,
    node_id: usize,
    base: Option<&Url>,
    out: &mut Vec<VRenderBlock>,
    image_urls: &mut Vec<String>,
    next_form_id: &mut usize,
    list_idx: Option<usize>,
) {
    if out.len() >= MAX_RENDER_BLOCKS {
        return;
    }
    let node = &tree.nodes[node_id];
    if styles.get(&node_id).is_some_and(|s| s.display_none) {
        return;
    }
    match &node.kind {
        VNodeKind::Document => {
            for &c in &node.children {
                build_blocks(tree, styles, c, base, out, image_urls, next_form_id, None);
            }
        }
        VNodeKind::Text(t) => {
            let clean = collapse_ws(t);
            if clean.len() >= 2 {
                out.push(VRenderBlock::Paragraph {
                    spans: vec![VInlineSpan {
                        text: clean,
                        href: None,
                        bold: false,
                        italic: false,
                        code: false,
                        color: None,
                    }],
                    color: None,
                    bg: None,
                });
            }
        }
        VNodeKind::Element { tag, .. } => match tag.as_str() {
            "script" | "style" | "noscript" | "svg" | "template" | "head" => {}
            "nav" => {
                let mut links = Vec::new();
                collect_nav_links(tree, styles, node_id, base, &mut links);
                if links.len() >= 2 {
                    out.push(VRenderBlock::NavBar { links });
                } else {
                    for &c in &node.children {
                        build_blocks(tree, styles, c, base, out, image_urls, next_form_id, None);
                    }
                }
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let level = tag.as_bytes()[1].saturating_sub(b'0').clamp(1, 6);
                let text = collapse_ws(&tree.inner_text(node_id));
                if !text.is_empty() {
                    let color = styles.get(&node_id).and_then(|s| s.color);
                    out.push(VRenderBlock::Heading { level, text, color });
                }
            }
            "p" => {
                let mut spans = Vec::new();
                let mut imgs = Vec::new();
                collect_inline_spans(tree, styles, node_id, base, &InlineCtx::default(), &mut spans, &mut imgs);
                if !spans.is_empty() {
                    let st = styles.get(&node_id);
                    out.push(VRenderBlock::Paragraph {
                        spans,
                        color: st.and_then(|s| s.color),
                        bg: st.and_then(|s| s.bg_color),
                    });
                }
                for im in imgs {
                    if let VRenderBlock::Image { ref url, .. } = im {
                        if image_urls.len() < MAX_IMAGES_PER_PAGE && !image_urls.contains(url) {
                            image_urls.push(url.clone());
                        }
                    }
                    out.push(im);
                }
            }
            "a" => {
                let mut spans = Vec::new();
                let mut imgs = Vec::new();
                let href = node.attr("href").and_then(|h| resolve_http_url(base, h));
                let ctx = InlineCtx {
                    href,
                    ..InlineCtx::default()
                };
                collect_inline_spans(tree, styles, node_id, base, &ctx, &mut spans, &mut imgs);
                for im in imgs {
                    if let VRenderBlock::Image { ref url, .. } = im {
                        if image_urls.len() < MAX_IMAGES_PER_PAGE && !image_urls.contains(url) {
                            image_urls.push(url.clone());
                        }
                    }
                    out.push(im);
                }
                if !spans.is_empty() {
                    out.push(VRenderBlock::Paragraph {
                        spans,
                        color: None,
                        bg: None,
                    });
                }
            }
            "img" => {
                if let Some(src) = node.attr("src").and_then(|s| resolve_http_url(base, s)) {
                    if image_urls.len() < MAX_IMAGES_PER_PAGE && !image_urls.contains(&src) {
                        image_urls.push(src.clone());
                    }
                    out.push(VRenderBlock::Image {
                        url: src,
                        alt: node.attr("alt").unwrap_or("").trim().to_string(),
                        link_href: None,
                        width_hint: node.attr("width").and_then(|w| w.parse().ok()),
                        height_hint: node.attr("height").and_then(|h| h.parse().ok()),
                    });
                }
            }
            "form" => {
                let fid = *next_form_id;
                *next_form_id += 1;
                if let Some(fb) = extract_form(tree, node_id, base, fid) {
                    out.push(fb);
                }
            }
            "table" => {
                if let Some(tb) = extract_table(tree, node_id) {
                    out.push(tb);
                }
            }
            "ol" => {
                for (i, &c) in node.children.iter().enumerate() {
                    build_blocks(tree, styles, c, base, out, image_urls, next_form_id, Some(i + 1));
                }
            }
            "ul" => {
                for &c in &node.children {
                    build_blocks(tree, styles, c, base, out, image_urls, next_form_id, None);
                }
            }
            "li" => {
                let mut spans = Vec::new();
                let mut imgs = Vec::new();
                collect_inline_spans(tree, styles, node_id, base, &InlineCtx::default(), &mut spans, &mut imgs);
                if !spans.is_empty() {
                    out.push(VRenderBlock::ListItem {
                        ordered_idx: list_idx,
                        spans,
                    });
                }
                for im in imgs {
                    out.push(im);
                }
            }
            "pre" => {
                let txt = tree.inner_text(node_id);
                let trimmed = txt.trim();
                if !trimmed.is_empty() {
                    out.push(VRenderBlock::Code(trimmed.to_string()));
                }
            }
            "blockquote" => {
                let txt = collapse_ws(&tree.inner_text(node_id));
                if !txt.is_empty() {
                    out.push(VRenderBlock::Quote(txt));
                }
            }
            "hr" => out.push(VRenderBlock::Divider),
            _ => {
                for &c in &node.children {
                    build_blocks(tree, styles, c, base, out, image_urls, next_form_id, None);
                }
            }
        },
    }
}

pub fn render_html_offline(
    requested_url: &str,
    final_url: &str,
    status_code: u16,
    html: &str,
    external_css: &[String],
    fetch_ms: u64,
    decompressed: bool,
    cookies_count: usize,
) -> VRenderDocument {
    let mut storage = HashMap::new();
    render_html_with_storage(
        requested_url,
        final_url,
        status_code,
        html,
        external_css,
        fetch_ms,
        decompressed,
        cookies_count,
        &mut storage,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn render_html_with_storage(
    requested_url: &str,
    final_url: &str,
    status_code: u16,
    html: &str,
    external_css: &[String],
    fetch_ms: u64,
    decompressed: bool,
    cookies_count: usize,
    origin_storage: &mut HashMap<String, String>,
) -> VRenderDocument {
    let t_parse = Instant::now();
    let mut tree = parse_html(html);
    let parse_us = t_parse.elapsed().as_micros() as u64;

    // Run vJS on executable inline scripts BEFORE CSS cascade & display list build
    // (skip YouTube Polymer pages since SPA hydrator handles their structured data)
    let is_yt = final_url.to_ascii_lowercase().contains("youtube.com")
        || final_url.to_ascii_lowercase().contains("youtu.be");
    let inline_scripts = if is_yt { Vec::new() } else { tree.inline_scripts() };
    let js_rep = if inline_scripts.is_empty() {
        js::VJsExecutionReport::default()
    } else {
        js::execute_page_scripts(&mut tree, final_url, &inline_scripts, origin_storage)
    };

    let t_css = Instant::now();
    let mut all_css = tree.inline_stylesheets();
    all_css.extend(external_css.iter().cloned());
    let (styles, css_rules) = resolve_tree_styles(&tree, &all_css);
    let (page_bg, page_fg) = resolve_page_theme(&tree, &styles);
    let css_us = t_css.elapsed().as_micros() as u64;

    let doc_base = Url::parse(final_url)
        .ok()
        .and_then(|u| match tree.base_href() {
            Some(bh) => u.join(bh).ok().or(Some(u)),
            None => Some(u),
        })
        .or_else(|| Url::parse(requested_url).ok());

    let mut blocks = Vec::new();
    let mut image_urls = Vec::new();
    let mut next_form_id = 1usize;
    build_blocks(
        &tree,
        &styles,
        tree.find_body(),
        doc_base.as_ref(),
        &mut blocks,
        &mut image_urls,
        &mut next_form_id,
        None,
    );

    let mut title = js_rep
        .updated_title
        .clone()
        .or_else(|| tree.title())
        .unwrap_or_else(|| fallback_title(final_url));
    let mut hydration_source = None;
    if let Some(hy) = hydrate::try_hydrate(html, &tree, final_url, blocks.len()) {
        hydration_source = Some(hy.source.to_string());
        if let Some(ht) = hy.title {
            title = ht;
        }
        blocks = hy.blocks;
        for u in hy.image_urls {
            if !image_urls.contains(&u) && image_urls.len() < MAX_IMAGES_PER_PAGE {
                image_urls.push(u);
            }
        }
    }

    let layout_nodes = blocks.iter().map(|b| match b {
        VRenderBlock::CardGrid { cards, .. } => cards.len() + 1,
        VRenderBlock::MediaHero(_) => 3,
        _ => 1,
    }).sum();

    VRenderDocument {
        requested_url: requested_url.to_string(),
        final_url: final_url.to_string(),
        status_code,
        title,
        blocks,
        images: HashMap::new(),
        page_bg,
        page_fg,
        dom_nodes: tree.node_count(),
        css_rules,
        layout_nodes,
        stylesheets_loaded: external_css.len(),
        images_loaded: 0,
        hydration_source,
        js_scripts_run: js_rep.scripts_run,
        js_scripts_failed: js_rep.scripts_failed,
        js_mutations: js_rep.dom_mutations,
        js_us: js_rep.js_us,
        js_console: js_rep.console_logs,
        raw_html: html.chars().take(256 * 1024).collect(),
        fetch_ms,
        parse_us,
        css_us,
        decompressed,
        cookies_count,
        error: None,
    }
}

#[derive(Clone, Default)]
pub struct VRenderPipeline {
    pub net: Arc<VNetClient>,
    origin_storage: Arc<Mutex<HashMap<String, HashMap<String, String>>>>,
}

impl VRenderPipeline {
    pub fn new(net: Arc<VNetClient>) -> Self {
        Self {
            net,
            origin_storage: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn fetch_and_render(&self, req: VNetRequest) -> VRenderDocument {
        let started = Instant::now();
        let reply = match self.net.send(&req) {
            Ok(r) => r,
            Err(err) => {
                let mut msg = err;
                if msg.contains("12007") {
                    if let Ok(u) = Url::parse(&req.url) {
                        if let Some(host) = u.host_str() {
                            if let Some(ip) = self.net.resolve_doh_a(host) {
                                msg = format!("{msg} · DoH (1.1.1.1) resolved {host} -> {ip}");
                            }
                        }
                    }
                }
                return VRenderDocument::from_error(&req.url, msg, started.elapsed().as_millis() as u64);
            }
        };

        let html = String::from_utf8_lossy(&reply.body).into_owned();
        let base_url = Url::parse(&reply.final_url).ok();
        let tree_preview = parse_html(&html);
        let css_hrefs: Vec<String> = tree_preview
            .stylesheet_hrefs()
            .into_iter()
            .filter_map(|h| resolve_http_url(base_url.as_ref(), &h))
            .take(MAX_EXTERNAL_CSS)
            .collect();

        let mut external_css = Vec::new();
        for css_url in css_hrefs {
            let creq = VNetRequest::get_asset(
                &css_url,
                "text/css,*/*;q=0.1",
                Some(reply.final_url.clone()),
                256 * 1024,
                2500,
            );
            if let Ok(cr) = self.net.get_cached(&creq) {
                if cr.status < 400 && !cr.body.is_empty() {
                    external_css.push(String::from_utf8_lossy(&cr.body).into_owned());
                }
            }
        }

        let origin_key = Url::parse(&reply.final_url)
            .map(|u| u.origin().ascii_serialization())
            .unwrap_or_default();
        let mut storage_copy = if req.private_mode || origin_key.is_empty() {
            HashMap::new()
        } else {
            self.origin_storage
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&origin_key)
                .cloned()
                .unwrap_or_default()
        };
        let mut doc = render_html_with_storage(
            &req.url,
            &reply.final_url,
            reply.status,
            &html,
            &external_css,
            reply.elapsed_ms,
            reply.decompressed,
            self.net.cookie_count(),
            &mut storage_copy,
        );
        if !req.private_mode && !origin_key.is_empty() && !storage_copy.is_empty() {
            self.origin_storage
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(origin_key, storage_copy);
        }
        if reply.status >= 400 && doc.blocks.is_empty() {
            doc.error = Some(format!("HTTP {} returned by server", reply.status));
        }

        // Gather unique image URLs across static <img>, MediaHero, and CardGrid
        let mut img_urls = Vec::new();
        let mut push_img = |u: &str| {
            if !u.is_empty()
                && img_urls.len() < MAX_IMAGES_PER_PAGE
                && !img_urls.iter().any(|x| x == u)
            {
                img_urls.push(u.to_string());
            }
        };
        for b in &doc.blocks {
            match b {
                VRenderBlock::Image { url, .. } => push_img(url),
                VRenderBlock::MediaHero(h) => push_img(&h.image_url),
                VRenderBlock::CardGrid { cards, .. } => {
                    for c in cards {
                        push_img(&c.image_url);
                    }
                }
                _ => {}
            }
        }

        if !img_urls.is_empty() {
            let mut decoded_pairs: Vec<(String, VDecodedImage)> = Vec::new();
            let referer = reply.final_url.clone();
            let chunk_size = (img_urls.len() + 3) / 4;
            std::thread::scope(|s| {
                let mut handles = Vec::new();
                for chunk in img_urls.chunks(chunk_size.max(1)) {
                    let net = Arc::clone(&self.net);
                    let ref_url = referer.clone();
                    handles.push(s.spawn(move || {
                        let mut local = Vec::new();
                        for iu in chunk {
                            let ireq = VNetRequest::get_asset(
                                iu,
                                "image/webp,image/png,image/jpeg,image/svg+xml,image/gif,*/*;q=0.8",
                                Some(ref_url.clone()),
                                1536 * 1024,
                                3500,
                            );
                            if let Ok(ir) = net.get_cached(&ireq) {
                                if ir.status < 400 {
                                    if let Some(im) = decode_image_rgba(iu, &ir.body, 720) {
                                        local.push((iu.clone(), im));
                                    }
                                }
                            }
                        }
                        local
                    }));
                }
                for h in handles {
                    if let Ok(local) = h.join() {
                        decoded_pairs.extend(local);
                    }
                }
            });
            for (u, im) in decoded_pairs {
                doc.images.insert(u, im);
            }
            doc.images_loaded = doc.images.len();
        }
        doc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_nav_inline_links_images_forms_tables_and_hides_none() {
        let html = r#"<!doctype html>
<html>
<head>
  <title>VaneSDK Demo</title>
  <style>.secret { display: none; } h1 { color: #2563eb; }</style>
</head>
<body>
  <nav><a href="/home">Home</a><a href="/docs">Docs</a></nav>
  <h1>Hello VaneSDK</h1>
  <div class="secret">Should not appear</div>
  <p>Read the <a href="/guide">full guide</a> now.</p>
  <img src="/hero.png" alt="Hero Banner">
  <form action="/search" method="GET">
    <input name="q" placeholder="Search web">
    <button type="submit">Go</button>
  </form>
  <table><tr><th>Layer</th><th>Status</th></tr><tr><td>vNet</td><td>Live</td></tr></table>
</body>
</html>"#;
        let doc = render_html_offline(
            "https://example.org/",
            "https://example.org/",
            200,
            html,
            &[],
            14,
            true,
            2,
        );
        assert_eq!(doc.title, "VaneSDK Demo");
        assert!(doc.decompressed);
        assert_eq!(doc.cookies_count, 2);
        assert!(doc.blocks.iter().any(|b| matches!(b, VRenderBlock::NavBar { links } if links.len() == 2)));
        assert!(doc.blocks.iter().any(|b| matches!(b, VRenderBlock::Heading { level: 1, color: Some(_), .. })));
        assert!(!doc.blocks.iter().any(|b| format!("{b:?}").contains("Should not appear")));
        assert!(doc.blocks.iter().any(|b| matches!(b, VRenderBlock::Image { url, .. } if url == "https://example.org/hero.png")));
        assert!(doc.blocks.iter().any(|b| matches!(b, VRenderBlock::Form { action, submit_label, fields, .. } if action == "https://example.org/search" && submit_label == "Go" && fields.len() == 1)));
        assert!(doc.blocks.iter().any(|b| matches!(b, VRenderBlock::Table { headers, rows } if headers.len() == 2 && rows.len() == 1)));
    }

    #[test]
    fn executes_inline_vjs_into_rendered_blocks() {
        let html = r#"<!doctype html><html><head><title>Before</title></head><body><div id="app"></div><script>
        document.title = "JS Rendered";
        document.getElementById("app").innerHTML = "<h2>Rendered by vJS</h2><p>Live DOM!</p>";
        </script></body></html>"#;
        let doc = render_html_offline("https://vjs.test/", "https://vjs.test/", 200, html, &[], 5, false, 0);
        assert_eq!(doc.title, "JS Rendered");
        assert_eq!(doc.js_scripts_run, 1);
        assert_eq!(doc.js_scripts_failed, 0);
        assert!(doc.js_mutations >= 2);
        assert!(doc.blocks.iter().any(|b| matches!(b, VRenderBlock::Heading { level: 2, text, .. } if text == "Rendered by vJS")));
    }

    #[test]
    #[ignore]
    fn live_fetch_real_https_sites() {
        let pipe = VRenderPipeline::new(Arc::new(VNetClient::new()));
        for url in [
            "https://example.com/",
            "https://www.rust-lang.org/",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        ] {
            let doc = pipe.fetch_and_render(VNetRequest::get(url));
            println!(
                "LIVE {url} -> status={} final={} ms={} dom={} css={} blocks={} imgs={} hydrate={:?} err={:?}",
                doc.status_code,
                doc.final_url,
                doc.fetch_ms,
                doc.dom_nodes,
                doc.css_rules,
                doc.blocks.len(),
                doc.images_loaded,
                doc.hydration_source,
                doc.error
            );
            assert!(doc.error.is_none(), "error for {url}: {:?}", doc.error);
            assert_eq!(doc.status_code, 200, "unexpected status for {url}");
            assert!(!doc.blocks.is_empty(), "empty blocks for {url}");
            if url.contains("youtube.com") {
                assert_eq!(doc.hydration_source.as_deref(), Some("YouTube SPA"));
                assert!(doc.blocks.iter().any(|b| matches!(b, VRenderBlock::MediaHero(_))), "missing YouTube MediaHero");
                assert!(doc.images_loaded >= 1, "expected at least 1 decoded YouTube thumbnail");
            }
        }
    }
}

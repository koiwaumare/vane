//! Pure-Rust `vCSS` cascade resolver, color parser, and specificity engine.

use std::collections::HashMap;

use crate::dom::{VDomNode, VHtmlTree};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl VColor {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub fn luminance(self) -> f32 {
        let lin = |c: u8| {
            let v = c as f32 / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    pub fn contrast_ratio(self, other: VColor) -> f32 {
        let l1 = self.luminance().max(other.luminance());
        let l2 = self.luminance().min(other.luminance());
        (l1 + 0.05) / (l2 + 0.05)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VTextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Default)]
pub struct VStyle {
    pub display_none: bool,
    pub color: Option<VColor>,
    pub bg_color: Option<VColor>,
    pub font_size: Option<f32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub text_align: Option<VTextAlign>,
}

#[derive(Debug, Clone)]
pub struct VCssRule {
    pub selector: String,
    pub specificity: u32,
    pub decls: Vec<(String, String)>,
}

pub fn parse_css_color(raw: &str) -> Option<VColor> {
    let s = raw.trim().to_ascii_lowercase();
    if let Some(hex) = s.strip_prefix('#') {
        return match hex.len() {
            3 => {
                let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
                let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
                let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
                Some(VColor::rgb(r, g, b))
            }
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(VColor::rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(VColor { r, g, b, a })
            }
            _ => None,
        };
    }
    if let Some(inner) = s.strip_prefix("rgb(").and_then(|x| x.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').collect();
        if parts.len() == 3 {
            let r = parts[0].trim().parse::<u8>().ok()?;
            let g = parts[1].trim().parse::<u8>().ok()?;
            let b = parts[2].trim().parse::<u8>().ok()?;
            return Some(VColor::rgb(r, g, b));
        }
    }
    if let Some(inner) = s.strip_prefix("rgba(").and_then(|x| x.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').collect();
        if parts.len() == 4 {
            let r = parts[0].trim().parse::<u8>().ok()?;
            let g = parts[1].trim().parse::<u8>().ok()?;
            let b = parts[2].trim().parse::<u8>().ok()?;
            let a = (parts[3].trim().parse::<f32>().ok()?.clamp(0.0, 1.0) * 255.0).round() as u8;
            return Some(VColor { r, g, b, a });
        }
    }
    match s.as_str() {
        "black" => Some(VColor::rgb(0, 0, 0)),
        "white" => Some(VColor::rgb(255, 255, 255)),
        "red" => Some(VColor::rgb(220, 38, 38)),
        "green" => Some(VColor::rgb(22, 163, 74)),
        "blue" => Some(VColor::rgb(37, 99, 235)),
        "navy" => Some(VColor::rgb(0, 0, 128)),
        "gray" | "grey" => Some(VColor::rgb(128, 128, 128)),
        "darkgray" | "darkgrey" => Some(VColor::rgb(85, 85, 85)),
        "lightgray" | "lightgrey" => Some(VColor::rgb(211, 211, 211)),
        "silver" => Some(VColor::rgb(192, 192, 192)),
        "yellow" => Some(VColor::rgb(234, 179, 8)),
        "orange" => Some(VColor::rgb(234, 88, 12)),
        "purple" => Some(VColor::rgb(126, 34, 206)),
        "pink" => Some(VColor::rgb(236, 72, 153)),
        "teal" => Some(VColor::rgb(13, 148, 136)),
        "cyan" => Some(VColor::rgb(6, 182, 212)),
        "brown" => Some(VColor::rgb(139, 69, 19)),
        "maroon" => Some(VColor::rgb(128, 0, 0)),
        "olive" => Some(VColor::rgb(128, 128, 0)),
        "lime" => Some(VColor::rgb(101, 163, 13)),
        "indigo" => Some(VColor::rgb(79, 70, 229)),
        "slate" => Some(VColor::rgb(100, 116, 139)),
        "transparent" => Some(VColor {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        }),
        _ => None,
    }
}

fn strip_css_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = &rest[start + 2..];
        if let Some(end) = rest.find("*/") {
            rest = &rest[end + 2..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn calc_specificity(sel: &str) -> u32 {
    let mut ids = 0u32;
    let mut classes = 0u32;
    let mut tags = 0u32;
    for part in sel.split_whitespace() {
        let mut s = part;
        if let Some(pos) = s.find('#') {
            ids += 1;
            if pos > 0 {
                tags += 1;
            }
            s = &s[pos..];
        }
        classes += s.matches('.').count() as u32;
        if !part.starts_with('#') && !part.starts_with('.') && !part.starts_with(':') {
            tags += 1;
        }
    }
    ids * 10_000 + classes * 100 + tags
}

fn parse_decls(body: &str) -> Vec<(String, String)> {
    body.split(';')
        .filter_map(|item| {
            let (k, v) = item.split_once(':')?;
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().replace("!important", "").trim().to_string();
            if key.is_empty() || val.is_empty() {
                None
            } else {
                Some((key, val))
            }
        })
        .collect()
}

pub fn parse_stylesheet(css: &str) -> Vec<VCssRule> {
    let clean = strip_css_comments(css);
    let mut rules = Vec::new();
    let mut chars = clean.chars().peekable();
    let mut buf = String::new();
    let mut depth = 0usize;
    let mut skipping_at = false;
    let mut cur_sel = String::new();

    while let Some(ch) = chars.next() {
        match ch {
            '{' => {
                if depth == 0 {
                    let trimmed = buf.trim();
                    if trimmed.starts_with('@') {
                        skipping_at = true;
                    } else {
                        cur_sel = trimmed.to_string();
                    }
                    buf.clear();
                } else {
                    buf.push(ch);
                }
                depth += 1;
            }
            '}' => {
                if depth == 0 {
                    continue;
                }
                depth -= 1;
                if depth == 0 {
                    if !skipping_at && !cur_sel.is_empty() {
                        let decls = parse_decls(&buf);
                        if !decls.is_empty() {
                            for sel in cur_sel.split(',') {
                                let s = sel.trim();
                                if !s.is_empty() && !s.contains("::") {
                                    rules.push(VCssRule {
                                        selector: s.to_string(),
                                        specificity: calc_specificity(s),
                                        decls: decls.clone(),
                                    });
                                }
                            }
                        }
                    }
                    skipping_at = false;
                    cur_sel.clear();
                    buf.clear();
                } else {
                    buf.push(ch);
                }
            }
            _ => {
                buf.push(ch);
            }
        }
    }
    rules
}

fn node_matches_simple(node: &VDomNode, sel: &str) -> bool {
    let Some(tag) = node.tag() else {
        return false;
    };
    let s = sel.trim().split(':').next().unwrap_or("").trim();
    if s.is_empty() || s == "*" {
        return true;
    }
    // Match the rightmost compound selector for fast cascade accuracy
    let last = s.split(|c: char| c.is_whitespace() || c == '>').rfind(|x| !x.is_empty()).unwrap_or(s);
    if let Some(id_want) = last.strip_prefix('#') {
        return node.attr("id").is_some_and(|v| v == id_want);
    }
    if let Some(rest) = last.strip_prefix('.') {
        let want_cls: Vec<&str> = rest.split('.').filter(|x| !x.is_empty()).collect();
        let have = node.classes();
        return !want_cls.is_empty() && want_cls.iter().all(|c| have.contains(c));
    }
    let (want_tag, after_tag) = if let Some(dot) = last.find('.') {
        (&last[..dot], Some(&last[dot + 1..]))
    } else if let Some(hash) = last.find('#') {
        (&last[..hash], None)
    } else {
        (last, None)
    };
    if !want_tag.eq_ignore_ascii_case(tag) {
        return false;
    }
    if let Some(cls_str) = after_tag {
        let have = node.classes();
        return cls_str.split('.').filter(|c| !c.is_empty()).all(|c| have.contains(&c));
    }
    if let Some(hash) = last.find('#') {
        return node.attr("id").is_some_and(|v| v == &last[hash + 1..]);
    }
    true
}

fn apply_decls(st: &mut VStyle, decls: &[(String, String)]) {
    for (k, v) in decls {
        let vl = v.to_ascii_lowercase();
        match k.as_str() {
            "display" if vl == "none" => st.display_none = true,
            "display" if vl != "none" => st.display_none = false,
            "visibility" if vl == "hidden" => st.display_none = true,
            "color" => {
                if let Some(c) = parse_css_color(&vl) {
                    if c.a > 10 {
                        st.color = Some(c);
                    }
                }
            }
            "background" | "background-color" => {
                for tok in vl.split_whitespace() {
                    if let Some(c) = parse_css_color(tok) {
                        if c.a > 20 {
                            st.bg_color = Some(c);
                            break;
                        }
                    }
                }
            }
            "font-size" => {
                if let Some(px) = vl.strip_suffix("px").and_then(|n| n.trim().parse::<f32>().ok()) {
                    st.font_size = Some(px.clamp(9.0, 56.0));
                }
            }
            "font-weight" => {
                st.bold = Some(vl == "bold" || vl == "bolder" || vl.parse::<u16>().is_ok_and(|w| w >= 600));
            }
            "font-style" => {
                st.italic = Some(vl == "italic" || vl == "oblique");
            }
            "text-align" => {
                st.text_align = match vl.as_str() {
                    "center" => Some(VTextAlign::Center),
                    "right" | "end" => Some(VTextAlign::Right),
                    _ => Some(VTextAlign::Left),
                };
            }
            _ => {}
        }
    }
}

pub fn resolve_tree_styles(
    tree: &VHtmlTree,
    stylesheets: &[String],
) -> (HashMap<usize, VStyle>, usize) {
    let mut all_rules = Vec::new();
    for css in stylesheets {
        all_rules.extend(parse_stylesheet(css));
    }
    let rule_count = all_rules.len();
    let mut sorted: Vec<(usize, &VCssRule)> = all_rules.iter().enumerate().collect();
    sorted.sort_by_key(|(idx, r)| (r.specificity, *idx));

    let mut out = HashMap::new();
    for node in &tree.nodes {
        if node.tag().is_none() {
            continue;
        }
        let mut st = VStyle::default();
        if node.attr("hidden").is_some() {
            st.display_none = true;
        }
        for (_, rule) in &sorted {
            if node_matches_simple(node, &rule.selector) {
                apply_decls(&mut st, &rule.decls);
            }
        }
        if let Some(inline) = node.attr("style") {
            let decls = parse_decls(inline);
            apply_decls(&mut st, &decls);
        }
        out.insert(node.id, st);
    }
    (out, rule_count)
}

pub fn resolve_page_theme(
    tree: &VHtmlTree,
    styles: &HashMap<usize, VStyle>,
) -> (Option<VColor>, Option<VColor>) {
    let body_id = tree.find_body();
    let body_st = styles.get(&body_id);
    let html_id = tree.elements_by_tag("html").into_iter().next();
    let html_st = html_id.and_then(|id| styles.get(&id));
    let bg = body_st
        .and_then(|s| s.bg_color)
        .or_else(|| html_st.and_then(|s| s.bg_color));
    let fg = body_st
        .and_then(|s| s.color)
        .or_else(|| html_st.and_then(|s| s.color));
    if let (Some(b), Some(f)) = (bg, fg) {
        if b.contrast_ratio(f) < 3.0 {
            return (bg, None);
        }
    }
    (bg, fg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::parse_html;

    #[test]
    fn parses_colors_cascade_and_inline_overrides() {
        assert_eq!(parse_css_color("#f0f"), Some(VColor::rgb(255, 0, 255)));
        assert_eq!(parse_css_color("#102030"), Some(VColor::rgb(16, 32, 48)));
        assert_eq!(parse_css_color("rgb(10, 20, 30)"), Some(VColor::rgb(10, 20, 30)));
        assert_eq!(parse_css_color("blue"), Some(VColor::rgb(37, 99, 235)));

        let tree = parse_html(
            r#"<html><head><style>
            /* comment */
            p { color: #333333; }
            .lead { color: #2563eb; }
            #hero { color: #dc2626; }
            .gone { display: none; }
            </style></head><body>
            <p id="hero" class="lead">Hero</p>
            <p class="lead" style="color: #16a34a">Inline wins</p>
            <div class="gone">Hidden</div>
            </body></html>"#,
        );
        let (styles, count) = resolve_tree_styles(&tree, &tree.inline_stylesheets());
        assert_eq!(count, 4);
        let ps = tree.elements_by_tag("p");
        assert_eq!(styles[&ps[0]].color, Some(VColor::rgb(0xDC, 0x26, 0x26)));
        assert_eq!(styles[&ps[1]].color, Some(VColor::rgb(0x16, 0xA3, 0x4A)));
        let div_id = tree.elements_by_tag("div")[0];
        assert!(styles[&div_id].display_none);
    }
}

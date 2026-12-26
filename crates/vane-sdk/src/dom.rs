//! Pure-Rust `vHTML5` Arena DOM builder with HTML5 entity decoding,
//! void-element handling, implicit auto-closing, and `<style>`/`<link>` access.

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

    pub fn classes(&self) -> Vec<&str> {
        self.attr("class")
            .map(|c| c.split_whitespace().collect())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone)]
pub struct VHtmlTree {
    pub nodes: Vec<VDomNode>,
    pub root: usize,
}

impl VHtmlTree {
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn inner_text(&self, node_id: usize) -> String {
        fn walk(tree: &VHtmlTree, id: usize, out: &mut String) {
            let node = &tree.nodes[id];
            match &node.kind {
                VNodeKind::Text(t) => out.push_str(t),
                VNodeKind::Element { tag, .. } => {
                    if matches!(tag.as_str(), "script" | "noscript" | "template" | "svg") {
                        return;
                    }
                    if tag == "br" {
                        out.push('\n');
                        return;
                    }
                    for &c in &node.children {
                        walk(tree, c, out);
                    }
                }
                VNodeKind::Document => {
                    for &c in &node.children {
                        walk(tree, c, out);
                    }
                }
            }
        }
        let mut s = String::new();
        if node_id < self.nodes.len() {
            walk(self, node_id, &mut s);
        }
        s
    }

    pub fn title(&self) -> Option<String> {
        for n in &self.nodes {
            if n.tag() == Some("title") {
                let txt = self.inner_text(n.id);
                let clean = txt.split_whitespace().collect::<Vec<_>>().join(" ");
                if !clean.is_empty() {
                    return Some(clean);
                }
            }
        }
        None
    }

    pub fn base_href(&self) -> Option<&str> {
        for n in &self.nodes {
            if n.tag() == Some("base") {
                if let Some(h) = n.attr("href") {
                    if !h.trim().is_empty() {
                        return Some(h.trim());
                    }
                }
            }
        }
        None
    }

    pub fn inline_stylesheets(&self) -> Vec<String> {
        let mut out = Vec::new();
        for n in &self.nodes {
            if n.tag() == Some("style") {
                let css = self.inner_text(n.id);
                if !css.trim().is_empty() {
                    out.push(css);
                }
            }
        }
        out
    }

    pub fn stylesheet_hrefs(&self) -> Vec<String> {
        let mut out = Vec::new();
        for n in &self.nodes {
            if n.tag() == Some("link") {
                let rel = n.attr("rel").unwrap_or("").to_ascii_lowercase();
                if rel.split_whitespace().any(|r| r == "stylesheet") {
                    if let Some(href) = n.attr("href") {
                        let t = href.trim();
                        if !t.is_empty() {
                            out.push(t.to_string());
                        }
                    }
                }
            }
        }
        out
    }

    pub fn find_body(&self) -> usize {
        for n in &self.nodes {
            if n.tag() == Some("body") {
                return n.id;
            }
        }
        self.root
    }

    pub fn elements_by_tag(&self, tag: &str) -> Vec<usize> {
        self.nodes
            .iter()
            .filter(|n| n.tag().is_some_and(|t| t.eq_ignore_ascii_case(tag)))
            .map(|n| n.id)
            .collect()
    }

    pub fn inline_scripts(&self) -> Vec<String> {
        let mut out = Vec::new();
        for n in &self.nodes {
            if n.tag() != Some("script") {
                continue;
            }
            if n.attr("src").is_some_and(|s| !s.trim().is_empty()) {
                continue;
            }
            let ty = n.attr("type").unwrap_or("").trim().to_ascii_lowercase();
            let is_js = ty.is_empty()
                || ty == "text/javascript"
                || ty == "application/javascript"
                || ty == "module"
                || ty == "text/ecmascript";
            if !is_js {
                continue;
            }
            let mut body = String::new();
            for &c in &n.children {
                if let VNodeKind::Text(ref t) = self.nodes[c].kind {
                    body.push_str(t);
                }
            }
            if !body.trim().is_empty() {
                out.push(body);
            }
        }
        out
    }

    pub fn find_by_id(&self, id: &str) -> Option<usize> {
        self.nodes
            .iter()
            .find(|n| n.attr("id").is_some_and(|v| v == id))
            .map(|n| n.id)
    }

    fn node_matches_sel(&self, node_id: usize, sel: &str) -> bool {
        let node = &self.nodes[node_id];
        let Some(tag) = node.tag() else {
            return false;
        };
        let s = sel.trim();
        if s.is_empty() {
            return false;
        }
        if s == "*" {
            return true;
        }
        if let Some(id_want) = s.strip_prefix('#') {
            return node.attr("id").is_some_and(|v| v == id_want);
        }
        if let Some(cls_want) = s.strip_prefix('.') {
            let have = node.classes();
            return cls_want
                .split('.')
                .filter(|c| !c.is_empty())
                .all(|c| have.contains(&c));
        }
        if let Some((t_part, c_part)) = s.split_once('.') {
            let have = node.classes();
            return (t_part.is_empty() || t_part.eq_ignore_ascii_case(tag))
                && c_part
                    .split('.')
                    .filter(|c| !c.is_empty())
                    .all(|c| have.contains(&c));
        }
        if let Some((t_part, id_part)) = s.split_once('#') {
            return (t_part.is_empty() || t_part.eq_ignore_ascii_case(tag))
                && node.attr("id").is_some_and(|v| v == id_part);
        }
        tag.eq_ignore_ascii_case(s)
    }

    pub fn find_first_selector(&self, sel: &str) -> Option<usize> {
        let first = sel.split(',').next().unwrap_or(sel).trim();
        // Match rightmost token for basic descendant selectors like "div p"
        let last = first.split_whitespace().last().unwrap_or(first);
        (0..self.nodes.len()).find(|&nid| self.node_matches_sel(nid, last))
    }

    pub fn find_all_selector(&self, sel: &str) -> Vec<usize> {
        let first = sel.split(',').next().unwrap_or(sel).trim();
        let last = first.split_whitespace().last().unwrap_or(first);
        (0..self.nodes.len())
            .filter(|&nid| self.node_matches_sel(nid, last))
            .collect()
    }

    pub fn set_attr(&mut self, node_id: usize, name: &str, value: String) {
        let Some(node) = self.nodes.get_mut(node_id) else {
            return;
        };
        if let VNodeKind::Element { attrs, .. } = &mut node.kind {
            if let Some(pair) = attrs.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(name)) {
                pair.1 = value;
            } else {
                attrs.push((name.to_ascii_lowercase(), value));
            }
        }
    }

    pub fn set_text_content(&mut self, node_id: usize, text: String) {
        if node_id >= self.nodes.len() {
            return;
        }
        let tid = self.nodes.len();
        self.nodes.push(VDomNode {
            id: tid,
            parent: Some(node_id),
            children: Vec::new(),
            kind: VNodeKind::Text(text),
        });
        self.nodes[node_id].children = vec![tid];
    }

    pub fn append_element(
        &mut self,
        parent_id: usize,
        tag: &str,
        text: &str,
        attrs: Vec<(String, String)>,
    ) -> usize {
        let eid = self.nodes.len();
        let mut child_ids = Vec::new();
        self.nodes.push(VDomNode {
            id: eid,
            parent: Some(parent_id),
            children: Vec::new(),
            kind: VNodeKind::Element {
                tag: tag.to_ascii_lowercase(),
                attrs,
            },
        });
        if !text.is_empty() {
            let tid = self.nodes.len();
            self.nodes.push(VDomNode {
                id: tid,
                parent: Some(eid),
                children: Vec::new(),
                kind: VNodeKind::Text(text.to_string()),
            });
            child_ids.push(tid);
        }
        self.nodes[eid].children = child_ids;
        if parent_id < self.nodes.len() {
            self.nodes[parent_id].children.push(eid);
        }
        eid
    }

    pub fn create_detached_element(&mut self, tag: &str) -> usize {
        let eid = self.nodes.len();
        self.nodes.push(VDomNode {
            id: eid,
            parent: None,
            children: Vec::new(),
            kind: VNodeKind::Element {
                tag: tag.to_ascii_lowercase(),
                attrs: Vec::new(),
            },
        });
        eid
    }

    pub fn attach_child(&mut self, parent_id: usize, child_id: usize) {
        if parent_id >= self.nodes.len() || child_id >= self.nodes.len() || parent_id == child_id {
            return;
        }
        if let Some(old_parent) = self.nodes[child_id].parent {
            if old_parent < self.nodes.len() {
                self.nodes[old_parent].children.retain(|&c| c != child_id);
            }
        }
        self.nodes[child_id].parent = Some(parent_id);
        if !self.nodes[parent_id].children.contains(&child_id) {
            self.nodes[parent_id].children.push(child_id);
        }
    }

    fn splice_fragment_under(&mut self, parent_id: usize, html: &str, replace: bool) {
        if parent_id >= self.nodes.len() {
            return;
        }
        let frag = parse_html(html);
        if replace {
            self.nodes[parent_id].children.clear();
        }
        let mut remap = vec![0usize; frag.nodes.len()];
        let roots: Vec<usize> = frag.nodes[frag.root].children.clone();
        fn clone_sub(
            dst: &mut VHtmlTree,
            src: &VHtmlTree,
            sid: usize,
            new_parent: usize,
            remap: &mut [usize],
        ) -> usize {
            let nid = dst.nodes.len();
            remap[sid] = nid;
            dst.nodes.push(VDomNode {
                id: nid,
                parent: Some(new_parent),
                children: Vec::new(),
                kind: src.nodes[sid].kind.clone(),
            });
            let mut kids = Vec::new();
            for &c in &src.nodes[sid].children {
                kids.push(clone_sub(dst, src, c, nid, remap));
            }
            dst.nodes[nid].children = kids;
            nid
        }
        for r in roots {
            let cid = clone_sub(self, &frag, r, parent_id, &mut remap);
            self.nodes[parent_id].children.push(cid);
        }
    }

    pub fn set_inner_html(&mut self, node_id: usize, html: &str) {
        self.splice_fragment_under(node_id, html, true);
    }

    pub fn append_html_fragment(&mut self, node_id: usize, html: &str) {
        self.splice_fragment_under(node_id, html, false);
    }

    pub fn set_title(&mut self, new_title: String) {
        if let Some(tid) = self.elements_by_tag("title").into_iter().next() {
            self.set_text_content(tid, new_title);
        } else {
            let root = self.root;
            self.append_element(root, "title", &new_title, Vec::new());
        }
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

fn auto_closes_same_or_sibling(open_tag: &str, new_tag: &str) -> bool {
    match new_tag {
        "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "table" | "section"
        | "article" | "header" | "footer" | "nav" | "main" | "blockquote" | "pre" | "hr"
        | "form" => open_tag == "p",
        "li" => open_tag == "li",
        "dt" | "dd" => matches!(open_tag, "dt" | "dd"),
        "option" => open_tag == "option",
        "td" | "th" => matches!(open_tag, "td" | "th"),
        "tr" => matches!(open_tag, "td" | "th" | "tr"),
        _ => false,
    }
}

pub fn decode_html_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        if let Some(semi) = rest.find(';') {
            if semi > 1 && semi <= 12 {
                let ent = &rest[1..semi];
                let decoded = match ent {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "nbsp" => Some(' '),
                    "mdash" => Some('—'),
                    "ndash" => Some('–'),
                    "copy" => Some('©'),
                    "reg" => Some('®'),
                    "trade" => Some('™'),
                    "hellip" => Some('…'),
                    "raquo" => Some('»'),
                    "laquo" => Some('«'),
                    "bull" => Some('•'),
                    "middot" => Some('·'),
                    "rsquo" => Some('\''),
                    "lsquo" => Some('\''),
                    "rdquo" => Some('"'),
                    "ldquo" => Some('"'),
                    other if other.starts_with("#x") || other.starts_with("#X") => {
                        u32::from_str_radix(&other[2..], 16)
                            .ok()
                            .and_then(char::from_u32)
                    }
                    other if other.starts_with('#') => {
                        other[1..].parse::<u32>().ok().and_then(char::from_u32)
                    }
                    _ => None,
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    rest = &rest[semi + 1..];
                    continue;
                }
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

fn parse_attributes(raw: &str) -> (Vec<(String, String)>, bool) {
    let mut attrs = Vec::new();
    let trimmed = raw.trim();
    let self_closing = trimmed.ends_with('/');
    let mut s = if self_closing {
        trimmed[..trimmed.len() - 1].trim()
    } else {
        trimmed
    };

    while !s.is_empty() {
        s = s.trim_start();
        if s.is_empty() {
            break;
        }
        let name_end = s
            .find(|c: char| c.is_whitespace() || c == '=' || c == '/')
            .unwrap_or(s.len());
        if name_end == 0 {
            s = &s[1..];
            continue;
        }
        let name = s[..name_end].to_ascii_lowercase();
        s = s[name_end..].trim_start();
        let val = if let Some(after_eq) = s.strip_prefix('=') {
            let after_eq = after_eq.trim_start();
            if let Some(q) = after_eq.chars().next().filter(|c| *c == '"' || *c == '\'') {
                let inner = &after_eq[q.len_utf8()..];
                if let Some(end_q) = inner.find(q) {
                    s = &inner[end_q + q.len_utf8()..];
                    decode_html_entities(&inner[..end_q])
                } else {
                    s = "";
                    decode_html_entities(inner)
                }
            } else {
                let end = after_eq
                    .find(|c: char| c.is_whitespace() || c == '>')
                    .unwrap_or(after_eq.len());
                s = &after_eq[end..];
                decode_html_entities(&after_eq[..end])
            }
        } else {
            String::new()
        };
        attrs.push((name, val));
    }
    (attrs, self_closing)
}

pub fn parse_html(input: &str) -> VHtmlTree {
    let mut nodes = vec![VDomNode {
        id: 0,
        parent: None,
        children: Vec::new(),
        kind: VNodeKind::Document,
    }];
    let mut stack: Vec<usize> = vec![0];
    let mut rest = input;

    while !rest.is_empty() {
        if let Some(lt) = rest.find('<') {
            if lt > 0 {
                let txt = decode_html_entities(&rest[..lt]);
                if !txt.trim().is_empty() {
                    let parent = *stack.last().unwrap_or(&0);
                    let id = nodes.len();
                    nodes.push(VDomNode {
                        id,
                        parent: Some(parent),
                        children: Vec::new(),
                        kind: VNodeKind::Text(txt),
                    });
                    nodes[parent].children.push(id);
                }
            }
            rest = &rest[lt..];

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
            let inside = &rest[1..gt];
            rest = &rest[gt + 1..];

            if let Some(closing) = inside.strip_prefix('/') {
                let close_tag = closing
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if let Some(pos) = stack
                    .iter()
                    .rposition(|&nid| nodes[nid].tag() == Some(close_tag.as_str()))
                {
                    if pos > 0 {
                        stack.truncate(pos);
                    }
                }
                continue;
            }

            let tag_end = inside
                .find(|c: char| c.is_whitespace() || c == '/')
                .unwrap_or(inside.len());
            if tag_end == 0 {
                continue;
            }
            let tag = inside[..tag_end].to_ascii_lowercase();
            let (attrs, self_closing) = parse_attributes(&inside[tag_end..]);

            // HTML5 implicit auto-close for unclosed <p>, <li>, <td>, <tr>, <option>
            while stack.len() > 1 {
                let top_id = *stack.last().unwrap();
                let should_pop = nodes[top_id]
                    .tag()
                    .is_some_and(|ot| auto_closes_same_or_sibling(ot, &tag));
                if should_pop {
                    stack.pop();
                } else {
                    break;
                }
            }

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

            // Preserve <style> raw text inside the DOM so vCSS can parse it
            if tag == "style" && !self_closing {
                let close_pat = "</style";
                let lower = rest.to_ascii_lowercase();
                if let Some(ci) = lower.find(close_pat) {
                    let raw_css = rest[..ci].to_string();
                    if !raw_css.trim().is_empty() {
                        let tid = nodes.len();
                        nodes.push(VDomNode {
                            id: tid,
                            parent: Some(id),
                            children: Vec::new(),
                            kind: VNodeKind::Text(raw_css),
                        });
                        nodes[id].children.push(tid);
                    }
                    if let Some(end_gt) = rest[ci..].find('>') {
                        rest = &rest[ci + end_gt + 1..];
                    } else {
                        rest = "";
                    }
                } else {
                    rest = "";
                }
                continue;
            }

            // Preserve <script> raw text inside the DOM so vJS can run executable inline scripts
            if tag == "script" && !self_closing {
                let close_pat = "</script";
                let lower = rest.to_ascii_lowercase();
                if let Some(ci) = lower.find(close_pat) {
                    let raw_js = rest[..ci].to_string();
                    if !raw_js.trim().is_empty() {
                        let tid = nodes.len();
                        nodes.push(VDomNode {
                            id: tid,
                            parent: Some(id),
                            children: Vec::new(),
                            kind: VNodeKind::Text(raw_js),
                        });
                        nodes[id].children.push(tid);
                    }
                    if let Some(end_gt) = rest[ci..].find('>') {
                        rest = &rest[ci + end_gt + 1..];
                    } else {
                        rest = "";
                    }
                } else {
                    rest = "";
                }
                continue;
            }

            // Skip raw content inside <noscript>, <svg>, <template>
            if matches!(tag.as_str(), "noscript" | "svg" | "template") && !self_closing {
                let close_pat = format!("</{tag}");
                let lower = rest.to_ascii_lowercase();
                if let Some(ci) = lower.find(&close_pat) {
                    if let Some(end_gt) = rest[ci..].find('>') {
                        rest = &rest[ci + end_gt + 1..];
                    } else {
                        rest = "";
                    }
                } else {
                    rest = "";
                }
                continue;
            }

            if !self_closing && !is_void_tag(&tag) {
                stack.push(id);
            }
        } else {
            let txt = decode_html_entities(rest);
            if !txt.trim().is_empty() {
                let parent = *stack.last().unwrap_or(&0);
                let id = nodes.len();
                nodes.push(VDomNode {
                    id,
                    parent: Some(parent),
                    children: Vec::new(),
                    kind: VNodeKind::Text(txt),
                });
                nodes[parent].children.push(id);
            }
            break;
        }
    }

    VHtmlTree { nodes, root: 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entities_implicit_closes_styles_and_links() {
        let html = r#"<!doctype html>
<html>
<head>
  <title>Vane &mdash; &#8220;Fast&#8221; &#x2605;</title>
  <link rel="stylesheet" href="/assets/app.css">
  <style>body { color: #111; } .hidden { display: none; }</style>
  <script>var bad = "<p>ignored</p>";</script>
</head>
<body>
  <p>First unclosed paragraph
  <p>Second paragraph
  <ul><li>One<li>Two</ul>
  <img src="/logo.png" alt="Logo">
  <form action="/search" method="GET"><input name="q" placeholder="Search"></form>
</body>
</html>"#;
        let tree = parse_html(html);
        assert_eq!(tree.title().as_deref(), Some("Vane — “Fast” ★"));
        assert_eq!(tree.stylesheet_hrefs(), vec!["/assets/app.css".to_string()]);
        assert_eq!(tree.inline_stylesheets().len(), 1);
        assert!(tree.inline_stylesheets()[0].contains(".hidden"));
        assert_eq!(tree.elements_by_tag("p").len(), 2);
        assert_eq!(tree.elements_by_tag("li").len(), 2);
        assert_eq!(tree.elements_by_tag("img").len(), 1);
        assert_eq!(tree.elements_by_tag("form").len(), 1);
        assert!(!tree.inner_text(tree.find_body()).contains("ignored"));
        assert_eq!(tree.inline_scripts().len(), 1);
        assert!(tree.inline_scripts()[0].contains("var bad"));
    }

    #[test]
    fn supports_dom_queries_and_live_mutations() {
        let mut tree = parse_html(r#"<html><body><div id="app"><p class="msg">Old</p></div></body></html>"#);
        let app = tree.find_by_id("app").unwrap();
        assert!(tree.find_first_selector(".msg").is_some());
        tree.set_inner_html(app, r#"<h2>Updated</h2><p>Fresh</p>"#);
        assert_eq!(tree.elements_by_tag("h2").len(), 1);
        let p = tree.find_first_selector("p").unwrap();
        tree.set_text_content(p, "Patched".to_string());
        assert_eq!(tree.inner_text(p), "Patched");
        tree.set_title("Dynamic Title".to_string());
        assert_eq!(tree.title().as_deref(), Some("Dynamic Title"));
    }
}

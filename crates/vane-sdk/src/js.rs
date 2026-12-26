//! **`vJS`** — Pure-Rust ECMAScript runtime & DOM bridge powered by **`boa_engine`**.
//!
//! Executes inline page `<script>` tags and interactive REPL expressions inside
//! a sandboxed Boa VM with loop-iteration and recursion safety limits, exposing
//! core Web APIs (`document`, `window`, `console`, `location`, `navigator`,
//! `localStorage`, `sessionStorage`, `setTimeout`, `queueMicrotask`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use boa_engine::property::Attribute;
use boa_engine::{js_string, Context, JsArgs, JsResult, JsValue, NativeFunction, Source};
use url::Url;

use crate::dom::VHtmlTree;

const MAX_SCRIPTS_PER_PAGE: usize = 16;
const MAX_SCRIPT_BYTES: usize = 96_000;
const LOOP_ITER_LIMIT: u64 = 150_000;
const RECURSION_LIMIT: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VJsConsoleEntry {
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct VJsExecutionReport {
    pub scripts_run: usize,
    pub scripts_failed: usize,
    pub dom_mutations: usize,
    pub js_us: u64,
    pub console_logs: Vec<VJsConsoleEntry>,
    pub updated_title: Option<String>,
    pub pending_nav: Option<String>,
}

struct BridgeState {
    tree: VHtmlTree,
    title: String,
    console_logs: Vec<VJsConsoleEntry>,
    local_storage: HashMap<String, String>,
    session_storage: HashMap<String, String>,
    dom_mutations: usize,
    updated_title: Option<String>,
    pending_nav: Option<String>,
}

fn push_log(st: &mut BridgeState, level: &str, msg: String) {
    if st.console_logs.len() < 120 {
        st.console_logs.push(VJsConsoleEntry {
            level: level.to_string(),
            message: msg,
        });
    }
}

fn js_arg_str(args: &[JsValue], idx: usize, ctx: &mut Context) -> String {
    args.get_or_undefined(idx)
        .to_string(ctx)
        .map(|s| s.to_std_string_escaped())
        .unwrap_or_default()
}

fn js_arg_i32(args: &[JsValue], idx: usize, ctx: &mut Context) -> i32 {
    args.get_or_undefined(idx).to_i32(ctx).unwrap_or(-1)
}

fn register_host_bridge(ctx: &mut Context, state: &Rc<RefCell<BridgeState>>) {
    let reg = |ctx: &mut Context, name: &str, len: usize, f: NativeFunction| {
        let _ = ctx.register_global_builtin_callable(js_string!(name), len, f);
    };

    // console bridge
    {
        let st = Rc::clone(state);
        // SAFETY: closure captures only pure-Rust Rc<RefCell<BridgeState>>, no Boa GC handles.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let lvl = js_arg_str(args, 0, ctx);
                let msg = js_arg_str(args, 1, ctx);
                push_log(&mut st.borrow_mut(), &lvl, msg);
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_log", 2, f);
    }

    // document title
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, _, _| {
                Ok(JsValue::from(js_string!(st.borrow().title.clone())))
            })
        };
        reg(ctx, "__vane_dom_get_title", 0, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let t = js_arg_str(args, 0, ctx);
                let mut g = st.borrow_mut();
                g.title = t.clone();
                g.updated_title = Some(t.clone());
                g.tree.set_title(t);
                g.dom_mutations += 1;
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_dom_set_title", 1, f);
    }

    // DOM queries
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let sel = js_arg_str(args, 0, ctx);
                let id = st
                    .borrow()
                    .tree
                    .find_first_selector(&sel)
                    .map(|n| n as i32)
                    .unwrap_or(-1);
                Ok(JsValue::from(id))
            })
        };
        reg(ctx, "__vane_dom_query", 1, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let id_str = js_arg_str(args, 0, ctx);
                let id = st
                    .borrow()
                    .tree
                    .find_by_id(&id_str)
                    .map(|n| n as i32)
                    .unwrap_or(-1);
                Ok(JsValue::from(id))
            })
        };
        reg(ctx, "__vane_dom_by_id", 1, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let sel = js_arg_str(args, 0, ctx);
                let joined = st
                    .borrow()
                    .tree
                    .find_all_selector(&sel)
                    .into_iter()
                    .take(128)
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                Ok(JsValue::from(js_string!(joined)))
            })
        };
        reg(ctx, "__vane_dom_query_all", 1, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, _, _| {
                Ok(JsValue::from(st.borrow().tree.find_body() as i32))
            })
        };
        reg(ctx, "__vane_dom_body", 0, f);
    }

    // Element text / html / attrs
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let id = js_arg_i32(args, 0, ctx);
                let txt = if id >= 0 {
                    st.borrow().tree.inner_text(id as usize)
                } else {
                    String::new()
                };
                Ok(JsValue::from(js_string!(txt)))
            })
        };
        reg(ctx, "__vane_dom_get_text", 1, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let id = js_arg_i32(args, 0, ctx);
                let txt = js_arg_str(args, 1, ctx);
                if id >= 0 {
                    let mut g = st.borrow_mut();
                    g.tree.set_text_content(id as usize, txt);
                    g.dom_mutations += 1;
                }
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_dom_set_text", 2, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let id = js_arg_i32(args, 0, ctx);
                let html = js_arg_str(args, 1, ctx);
                if id >= 0 {
                    let mut g = st.borrow_mut();
                    g.tree.set_inner_html(id as usize, &html);
                    g.dom_mutations += 1;
                }
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_dom_set_html", 2, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let html = js_arg_str(args, 0, ctx);
                let mut g = st.borrow_mut();
                let body = g.tree.find_body();
                g.tree.append_html_fragment(body, &html);
                g.dom_mutations += 1;
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_dom_write", 1, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let id = js_arg_i32(args, 0, ctx);
                let tag = if id >= 0 {
                    st.borrow()
                        .tree
                        .nodes
                        .get(id as usize)
                        .and_then(|n| n.tag())
                        .unwrap_or("")
                        .to_ascii_uppercase()
                } else {
                    String::new()
                };
                Ok(JsValue::from(js_string!(tag)))
            })
        };
        reg(ctx, "__vane_dom_get_tag", 1, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let id = js_arg_i32(args, 0, ctx);
                let name = js_arg_str(args, 1, ctx);
                let val = if id >= 0 {
                    st.borrow()
                        .tree
                        .nodes
                        .get(id as usize)
                        .and_then(|n| n.attr(&name))
                        .unwrap_or("")
                        .to_string()
                } else {
                    String::new()
                };
                Ok(JsValue::from(js_string!(val)))
            })
        };
        reg(ctx, "__vane_dom_get_attr", 2, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let id = js_arg_i32(args, 0, ctx);
                let name = js_arg_str(args, 1, ctx);
                let val = js_arg_str(args, 2, ctx);
                if id >= 0 {
                    let mut g = st.borrow_mut();
                    g.tree.set_attr(id as usize, &name, val);
                    g.dom_mutations += 1;
                }
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_dom_set_attr", 3, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let tag = js_arg_str(args, 0, ctx);
                let mut g = st.borrow_mut();
                let id = g.tree.create_detached_element(&tag);
                g.dom_mutations += 1;
                Ok(JsValue::from(id as i32))
            })
        };
        reg(ctx, "__vane_dom_create", 1, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let pid = js_arg_i32(args, 0, ctx);
                let cid = js_arg_i32(args, 1, ctx);
                if pid >= 0 && cid >= 0 {
                    let mut g = st.borrow_mut();
                    g.tree.attach_child(pid as usize, cid as usize);
                    g.dom_mutations += 1;
                }
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_dom_append", 2, f);
    }

    // storage bridge
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let kind = js_arg_str(args, 0, ctx);
                let key = js_arg_str(args, 1, ctx);
                let g = st.borrow();
                let map = if kind == "session" {
                    &g.session_storage
                } else {
                    &g.local_storage
                };
                match map.get(&key) {
                    Some(v) => Ok(JsValue::from(js_string!(v.clone()))),
                    None => Ok(JsValue::null()),
                }
            })
        };
        reg(ctx, "__vane_storage_get", 2, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let kind = js_arg_str(args, 0, ctx);
                let key = js_arg_str(args, 1, ctx);
                let val = js_arg_str(args, 2, ctx);
                let mut g = st.borrow_mut();
                if kind == "session" {
                    g.session_storage.insert(key, val);
                } else {
                    g.local_storage.insert(key, val);
                }
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_storage_set", 3, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let kind = js_arg_str(args, 0, ctx);
                let key = js_arg_str(args, 1, ctx);
                let mut g = st.borrow_mut();
                if kind == "session" {
                    g.session_storage.remove(&key);
                } else {
                    g.local_storage.remove(&key);
                }
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_storage_remove", 2, f);
    }
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let kind = js_arg_str(args, 0, ctx);
                let mut g = st.borrow_mut();
                if kind == "session" {
                    g.session_storage.clear();
                } else {
                    g.local_storage.clear();
                }
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_storage_clear", 1, f);
    }

    // navigation bridge
    {
        let st = Rc::clone(state);
        // SAFETY: captures only pure-Rust Rc<RefCell<BridgeState>>.
        let f = unsafe {
            NativeFunction::from_closure(move |_, args, ctx| {
                let raw = js_arg_str(args, 0, ctx);
                if raw.starts_with("http://") || raw.starts_with("https://") {
                    st.borrow_mut().pending_nav = Some(raw);
                }
                Ok(JsValue::undefined())
            })
        };
        reg(ctx, "__vane_nav", 1, f);
    }
}

fn bootstrap_web_apis(ctx: &mut Context, page_url: &str) -> JsResult<()> {
    let parsed = Url::parse(page_url).ok();
    let origin = parsed
        .as_ref()
        .map(|u| u.origin().ascii_serialization())
        .unwrap_or_default();
    let protocol = parsed
        .as_ref()
        .map(|u| format!("{}:", u.scheme()))
        .unwrap_or_else(|| "https:".to_string());
    let hostname = parsed
        .as_ref()
        .and_then(|u| u.host_str().map(|s| s.to_string()))
        .unwrap_or_default();
    let pathname = parsed
        .as_ref()
        .map(|u| u.path().to_string())
        .unwrap_or_else(|| "/".to_string());
    let search = parsed
        .as_ref()
        .and_then(|u| u.query().map(|q| format!("?{q}")))
        .unwrap_or_default();

    let url_json = serde_json::to_string(page_url).unwrap_or_else(|_| "\"\"".to_string());
    let origin_json = serde_json::to_string(&origin).unwrap_or_else(|_| "\"\"".to_string());
    let proto_json = serde_json::to_string(&protocol).unwrap_or_else(|_| "\"https:\"".to_string());
    let host_json = serde_json::to_string(&hostname).unwrap_or_else(|_| "\"\"".to_string());
    let path_json = serde_json::to_string(&pathname).unwrap_or_else(|_| "\"/\"".to_string());
    let search_json = serde_json::to_string(&search).unwrap_or_else(|_| "\"\"".to_string());

    let boot = format!(
        r#"
globalThis.window = globalThis;
globalThis.self = globalThis;
globalThis.__vane_listeners = {{}};
globalThis.__vane_timers = [];

globalThis.console = {{
  log: function() {{ __vane_log("log", Array.from(arguments).map(String).join(" ")); }},
  info: function() {{ __vane_log("info", Array.from(arguments).map(String).join(" ")); }},
  warn: function() {{ __vane_log("warn", Array.from(arguments).map(String).join(" ")); }},
  error: function() {{ __vane_log("error", Array.from(arguments).map(String).join(" ")); }},
}};

globalThis.navigator = {{
  userAgent: "VaneOS/1.6.11 vJS/0.3",
  language: "en-US",
  languages: ["en-US", "en"],
  platform: "Win32",
  cookieEnabled: true,
}};

globalThis.location = {{
  href: {url_json},
  origin: {origin_json},
  protocol: {proto_json},
  hostname: {host_json},
  pathname: {path_json},
  search: {search_json},
  assign: function(u) {{ __vane_nav(String(u)); }},
  replace: function(u) {{ __vane_nav(String(u)); }},
}};

function __vane_make_storage(kind) {{
  return {{
    getItem: function(k) {{ return __vane_storage_get(kind, String(k)); }},
    setItem: function(k, v) {{ __vane_storage_set(kind, String(k), String(v)); }},
    removeItem: function(k) {{ __vane_storage_remove(kind, String(k)); }},
    clear: function() {{ __vane_storage_clear(kind); }},
  }};
}}
globalThis.localStorage = __vane_make_storage("local");
globalThis.sessionStorage = __vane_make_storage("session");

class VElement {{
  constructor(id) {{
    this.__id = id;
    this.style = {{}};
    this.classList = {{
      add: (c) => {{
        const cur = __vane_dom_get_attr(this.__id, "class");
        const parts = cur ? cur.split(/\s+/).filter(Boolean) : [];
        if (!parts.includes(c)) parts.push(c);
        __vane_dom_set_attr(this.__id, "class", parts.join(" "));
      }},
      remove: (c) => {{
        const cur = __vane_dom_get_attr(this.__id, "class");
        const parts = cur ? cur.split(/\s+/).filter(x => x !== c) : [];
        __vane_dom_set_attr(this.__id, "class", parts.join(" "));
      }},
      contains: (c) => {{
        const cur = __vane_dom_get_attr(this.__id, "class");
        return cur ? cur.split(/\s+/).includes(c) : false;
      }},
    }};
  }}
  get textContent() {{ return __vane_dom_get_text(this.__id); }}
  set textContent(v) {{ __vane_dom_set_text(this.__id, v == null ? "" : String(v)); }}
  get innerText() {{ return __vane_dom_get_text(this.__id); }}
  set innerText(v) {{ __vane_dom_set_text(this.__id, v == null ? "" : String(v)); }}
  set innerHTML(v) {{ __vane_dom_set_html(this.__id, v == null ? "" : String(v)); }}
  get innerHTML() {{ return __vane_dom_get_text(this.__id); }}
  get tagName() {{ return __vane_dom_get_tag(this.__id); }}
  get id() {{ return __vane_dom_get_attr(this.__id, "id"); }}
  set id(v) {{ __vane_dom_set_attr(this.__id, "id", String(v)); }}
  getAttribute(k) {{
    const v = __vane_dom_get_attr(this.__id, String(k));
    return v === "" ? null : v;
  }}
  setAttribute(k, v) {{ __vane_dom_set_attr(this.__id, String(k), String(v)); }}
  appendChild(child) {{
    if (child && typeof child.__id === "number") {{
      __vane_dom_append(this.__id, child.__id);
    }}
    return child;
  }}
  addEventListener() {{}}
}}

function __vane_wrap(id) {{ return id >= 0 ? new VElement(id) : null; }}

globalThis.document = {{
  get title() {{ return __vane_dom_get_title(); }},
  set title(v) {{ __vane_dom_set_title(v == null ? "" : String(v)); }},
  get body() {{ return __vane_wrap(__vane_dom_body()); }},
  get documentElement() {{ return __vane_wrap(0); }},
  readyState: "interactive",
  URL: {url_json},
  getElementById: function(id) {{ return __vane_wrap(__vane_dom_by_id(String(id))); }},
  querySelector: function(sel) {{ return __vane_wrap(__vane_dom_query(String(sel))); }},
  querySelectorAll: function(sel) {{
    const raw = __vane_dom_query_all(String(sel));
    if (!raw) return [];
    return raw.split(",").filter(Boolean).map(n => new VElement(Number(n)));
  }},
  createElement: function(tag) {{ return new VElement(__vane_dom_create(String(tag))); }},
  write: function(html) {{ __vane_dom_write(String(html)); }},
  addEventListener: function(ev, fn) {{
    if (typeof fn !== "function") return;
    const key = String(ev);
    if (!__vane_listeners[key]) __vane_listeners[key] = [];
    __vane_listeners[key].push(fn);
  }},
}};

globalThis.addEventListener = function(ev, fn) {{ document.addEventListener(ev, fn); }};
globalThis.setTimeout = function(fn, ms) {{
  const delay = Number(ms || 0);
  if (typeof fn === "function" && delay <= 50) {{
    __vane_timers.push(fn);
  }}
  return __vane_timers.length;
}};
globalThis.clearTimeout = function() {{}};
globalThis.queueMicrotask = function(fn) {{
  if (typeof fn === "function") __vane_timers.push(fn);
}};
globalThis.requestAnimationFrame = function(fn) {{
  if (typeof fn === "function") __vane_timers.push(fn);
  return 0;
}};
"#
    );

    let _ = ctx.eval(Source::from_bytes(boot.as_bytes()))?;
    let _ = ctx.global_object().set(
        js_string!("__vane_ready"),
        JsValue::from(true),
        false,
        ctx,
    );
    let _ = Attribute::READONLY;
    Ok(())
}

fn flush_events_and_timers(ctx: &mut Context) {
    let flush = r#"
document.readyState = "complete";
for (const ev of ["DOMContentLoaded", "load"]) {
  const list = __vane_listeners[ev] || [];
  for (const fn of list) { try { fn({ type: ev }); } catch (e) { console.error(String(e)); } }
}
const timers = __vane_timers.splice(0, 24);
for (const fn of timers) { try { fn(); } catch (e) { console.error(String(e)); } }
"#;
    let _ = ctx.eval(Source::from_bytes(flush.as_bytes()));
}

pub fn execute_page_scripts(
    tree: &mut VHtmlTree,
    url: &str,
    scripts: &[String],
    origin_storage: &mut HashMap<String, String>,
) -> VJsExecutionReport {
    let started = Instant::now();
    let mut report = VJsExecutionReport::default();
    if scripts.is_empty() {
        return report;
    }

    let initial_title = tree.title().unwrap_or_default();
    let state = Rc::new(RefCell::new(BridgeState {
        tree: tree.clone(),
        title: initial_title,
        console_logs: Vec::new(),
        local_storage: origin_storage.clone(),
        session_storage: HashMap::new(),
        dom_mutations: 0,
        updated_title: None,
        pending_nav: None,
    }));

    let mut ctx = Context::default();
    ctx.runtime_limits_mut()
        .set_loop_iteration_limit(LOOP_ITER_LIMIT);
    ctx.runtime_limits_mut()
        .set_recursion_limit(RECURSION_LIMIT);

    register_host_bridge(&mut ctx, &state);
    if let Err(err) = bootstrap_web_apis(&mut ctx, url) {
        report.console_logs.push(VJsConsoleEntry {
            level: "error".to_string(),
            message: format!("vJS bootstrap failed: {err}"),
        });
        return report;
    }

    for src in scripts.iter().take(MAX_SCRIPTS_PER_PAGE) {
        if src.len() > MAX_SCRIPT_BYTES {
            continue;
        }
        report.scripts_run += 1;
        if let Err(err) = ctx.eval(Source::from_bytes(src.as_bytes())) {
            report.scripts_failed += 1;
            push_log(
                &mut state.borrow_mut(),
                "error",
                format!("Script error: {err}"),
            );
        }
    }

    flush_events_and_timers(&mut ctx);

    let finished = state.borrow();
    *tree = finished.tree.clone();
    *origin_storage = finished.local_storage.clone();
    report.dom_mutations = finished.dom_mutations;
    report.console_logs = finished.console_logs.clone();
    report.updated_title = finished.updated_title.clone();
    report.pending_nav = finished.pending_nav.clone();
    report.js_us = started.elapsed().as_micros() as u64;
    report
}

pub fn eval_repl_snippet(
    tree: &mut VHtmlTree,
    url: &str,
    code: &str,
    origin_storage: &mut HashMap<String, String>,
) -> (Result<String, String>, Vec<VJsConsoleEntry>, usize) {
    let initial_title = tree.title().unwrap_or_default();
    let state = Rc::new(RefCell::new(BridgeState {
        tree: tree.clone(),
        title: initial_title,
        console_logs: Vec::new(),
        local_storage: origin_storage.clone(),
        session_storage: HashMap::new(),
        dom_mutations: 0,
        updated_title: None,
        pending_nav: None,
    }));

    let mut ctx = Context::default();
    ctx.runtime_limits_mut()
        .set_loop_iteration_limit(LOOP_ITER_LIMIT);
    ctx.runtime_limits_mut()
        .set_recursion_limit(RECURSION_LIMIT);

    register_host_bridge(&mut ctx, &state);
    if let Err(e) = bootstrap_web_apis(&mut ctx, url) {
        return (Err(format!("vJS bootstrap failed: {e}")), Vec::new(), 0);
    }

    let result = match ctx.eval(Source::from_bytes(code.as_bytes())) {
        Ok(val) => {
            let s = val
                .to_string(&mut ctx)
                .map(|js| js.to_std_string_escaped())
                .unwrap_or_else(|_| "undefined".to_string());
            Ok(s)
        }
        Err(err) => Err(err.to_string()),
    };
    flush_events_and_timers(&mut ctx);

    let finished = state.borrow();
    *tree = finished.tree.clone();
    *origin_storage = finished.local_storage.clone();
    (
        result,
        finished.console_logs.clone(),
        finished.dom_mutations,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::parse_html;

    #[test]
    fn executes_dom_mutations_title_create_element_and_console() {
        let mut tree = parse_html(
            r#"<html><head><title>Before</title></head><body><p id="status">init</p><div id="box"></div></body></html>"#,
        );
        let scripts = vec![
            r#"
            document.title = "After vJS";
            document.getElementById("status").textContent = "ready!";
            document.getElementById("box").innerHTML = "<h2>Dynamic</h2>";
            const p = document.createElement("p");
            p.textContent = "Appended by vJS";
            document.body.appendChild(p);
            localStorage.setItem("theme", "glass");
            console.log("ok:", localStorage.getItem("theme"));
            "#
            .to_string(),
        ];
        let mut storage = HashMap::new();
        let rep = execute_page_scripts(&mut tree, "https://example.org/", &scripts, &mut storage);
        assert_eq!(rep.scripts_run, 1);
        assert_eq!(rep.scripts_failed, 0);
        assert!(rep.dom_mutations >= 4);
        assert_eq!(tree.title().as_deref(), Some("After vJS"));
        assert_eq!(tree.inner_text(tree.find_by_id("status").unwrap()), "ready!");
        assert_eq!(tree.elements_by_tag("h2").len(), 1);
        assert!(tree.inner_text(tree.find_body()).contains("Appended by vJS"));
        assert_eq!(storage.get("theme").map(String::as_str), Some("glass"));
        assert!(rep.console_logs.iter().any(|l| l.message.contains("ok: glass")));
    }

    #[test]
    fn aborts_infinite_loop_safely_within_budget() {
        let mut tree = parse_html("<html><body><p>Safe</p></body></html>");
        let scripts = vec!["while (true) {}".to_string()];
        let mut storage = HashMap::new();
        let rep = execute_page_scripts(&mut tree, "https://example.org/", &scripts, &mut storage);
        assert_eq!(rep.scripts_run, 1);
        assert_eq!(rep.scripts_failed, 1);
        assert!(!rep.console_logs.is_empty());
    }

    #[test]
    fn fires_dom_content_loaded_and_short_timers() {
        let mut tree = parse_html(r#"<html><body><div id="out">none</div></body></html>"#);
        let scripts = vec![
            r#"
            document.addEventListener("DOMContentLoaded", () => {
              document.getElementById("out").textContent = "loaded";
            });
            setTimeout(() => {
              const b = document.createElement("p");
              b.textContent = "timer-fired";
              document.body.appendChild(b);
            }, 0);
            "#
            .to_string(),
        ];
        let mut storage = HashMap::new();
        let rep = execute_page_scripts(&mut tree, "https://example.org/", &scripts, &mut storage);
        assert_eq!(rep.scripts_failed, 0);
        assert_eq!(tree.inner_text(tree.find_by_id("out").unwrap()), "loaded");
        assert!(tree.inner_text(tree.find_body()).contains("timer-fired"));
    }

    #[test]
    fn repl_evaluates_expressions_and_queries_dom() {
        let mut tree = parse_html(
            r#"<html><body><a href="/1">One</a><a href="/2">Two</a></body></html>"#,
        );
        let mut storage = HashMap::new();
        let (res1, _, _) = eval_repl_snippet(&mut tree, "https://example.org/", "2 + 2 * 10", &mut storage);
        assert_eq!(res1.unwrap(), "22");
        let (res2, _, _) = eval_repl_snippet(
            &mut tree,
            "https://example.org/",
            "document.querySelectorAll('a').length",
            &mut storage,
        );
        assert_eq!(res2.unwrap(), "2");
    }
}

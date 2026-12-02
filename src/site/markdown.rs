//! Markdown → HTML. Laravel Rust'ta Markdown yok (eksik); `pulldown-cmark` kullanılır.
//! Astro'nun çıktısına yaklaşmak için: GFM tabloları, akıllı tırnak, başlık kimlikleri (github-slugger)
//! ve Shiki biçiminde kod blokları (github-dark-dimmed teması, `syntect` ile).

use std::collections::HashMap;
use std::fmt::Write;
use std::str::FromStr;
use std::sync::OnceLock;

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::Serialize;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Color, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings};
use syntect::parsing::SyntaxSet;

#[derive(Debug, Clone, Serialize)]
pub struct Heading {
    pub depth: u8,
    pub slug: String,
    pub text: String,
}

pub struct Rendered {
    pub html: String,
    pub headings: Vec<Heading>,
}

pub fn render(md: &str) -> Rendered {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_SMART_PUNCTUATION;
    let events: Vec<Event> = Parser::new_ext(md, opts).collect();
    let mut out: Vec<Event> = Vec::with_capacity(events.len());
    let mut headings = Vec::new();
    let mut slugger = Slugger::default();
    let mut i = 0;
    while i < events.len() {
        match &events[i] {
            Event::Start(Tag::Heading { level, .. }) => {
                // başlığın düz metni (kimlik ve içindekiler için)
                let mut j = i + 1;
                let mut text = String::new();
                while !matches!(events[j], Event::End(TagEnd::Heading(_))) {
                    if let Event::Text(t) | Event::Code(t) = &events[j] {
                        text.push_str(t);
                    }
                    j += 1;
                }
                let slug = slugger.slug(&text);
                let depth = heading_depth(*level);
                out.push(Event::Html(format!("<h{depth} id=\"{slug}\">").into()));
                out.extend(events[i + 1..j].iter().cloned());
                out.push(Event::Html(format!("</h{depth}>").into()));
                headings.push(Heading { depth, slug, text });
                i = j + 1;
                continue;
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(l) if !l.is_empty() => l.split_whitespace().next().unwrap_or("").to_owned(),
                    _ => String::new(),
                };
                let mut j = i + 1;
                let mut code = String::new();
                while !matches!(events[j], Event::End(TagEnd::CodeBlock)) {
                    if let Event::Text(t) = &events[j] {
                        code.push_str(t);
                    }
                    j += 1;
                }
                out.push(Event::Html(code_block(&code, &lang).into()));
                i = j + 1;
                continue;
            }
            e => out.push(e.clone()),
        }
        i += 1;
    }
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, out.into_iter());
    Rendered { html, headings }
}

fn heading_depth(l: HeadingLevel) -> u8 {
    l as u8
}

/// github-slugger: küçük harf, noktalama silinir, boşluk → "-", tekrarlara -1, -2 eklenir
#[derive(Default)]
struct Slugger(HashMap<String, usize>);

impl Slugger {
    fn slug(&mut self, text: &str) -> String {
        let base: String = text
            .to_lowercase()
            .chars()
            .filter_map(|c| match c {
                ' ' => Some('-'),
                '-' | '_' => Some(c),
                c if c.is_alphanumeric() || is_mark(c) => Some(c),
                _ => None,
            })
            .collect();
        let mut slug = base.clone();
        let n = self.0.entry(base.clone()).or_insert(0);
        if *n > 0 {
            slug = format!("{base}-{n}");
        }
        *n += 1;
        slug
    }
}

/// Birleşik işaretler (İ → "i̇" küçültmesindeki nokta gibi) slug'da kalır
fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x20D0..=0x20FF)
}

struct Hl {
    syntaxes: SyntaxSet,
    theme: Theme,
}

fn hl() -> &'static Hl {
    static HL: OnceLock<Hl> = OnceLock::new();
    HL.get_or_init(|| Hl { syntaxes: SyntaxSet::load_defaults_newlines(), theme: shiki_theme() })
}

/// Shiki'nin github-dark-dimmed temasını (VS Code JSON) syntect temasına çevirir
fn shiki_theme() -> Theme {
    let json: serde_json::Value =
        serde_json::from_str(include_str!("../../resources/themes/github-dark-dimmed.json")).expect("tema");
    let color = |s: &str| {
        let h = s.trim_start_matches('#');
        let b = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
        Some(Color { r: b(0)?, g: b(2)?, b: b(4)?, a: 0xFF })
    };
    let mut scopes = Vec::new();
    for rule in json["tokenColors"].as_array().into_iter().flatten() {
        let sel = match &rule["scope"] {
            serde_json::Value::Array(a) => a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "),
            serde_json::Value::String(s) => s.clone(),
            _ => continue,
        };
        let Some(fg) = rule["settings"]["foreground"].as_str().and_then(color) else { continue };
        let Ok(scope) = ScopeSelectors::from_str(&sel) else { continue };
        scopes.push(ThemeItem { scope, style: StyleModifier { foreground: Some(fg), background: None, font_style: None } });
    }
    Theme {
        name: Some("github-dark-dimmed".into()),
        author: None,
        settings: ThemeSettings {
            foreground: json["colors"]["editor.foreground"].as_str().and_then(color),
            background: json["colors"]["editor.background"].as_str().and_then(color),
            ..Default::default()
        },
        scopes,
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Shiki'nin HTML biçimi: her satır `<span class="line">`, her parça renkli `<span>`
fn code_block(code: &str, lang: &str) -> String {
    let data_lang = if lang.is_empty() { "plaintext" } else { lang };
    let mut s = format!(
        "<pre class=\"astro-code github-dark-dimmed\" style=\"background-color:#22272e;color:#adbac7; overflow-x: auto;\" tabindex=\"0\" data-language=\"{data_lang}\"><code>"
    );
    let h = hl();
    let syntax = match lang {
        "" | "text" | "plaintext" => None,
        "sh" | "shell" | "zsh" => h.syntaxes.find_syntax_by_token("bash"),
        l => h.syntaxes.find_syntax_by_token(l),
    };
    let code = code.strip_suffix('\n').unwrap_or(code);
    let mut lines = Vec::new();
    match syntax {
        None => {
            for line in code.split('\n') {
                // Shiki düz metinde boş satırı da <span></span> ile sarar (renkli dillerde boş bırakır)
                lines.push(format!("<span>{}</span>", esc(line)));
            }
        }
        Some(syn) => {
            let mut hlr = HighlightLines::new(syn, &h.theme);
            for line in code.split('\n') {
                let with_nl = format!("{line}\n");
                let ranges = hlr.highlight_line(&with_nl, &h.syntaxes).unwrap_or_default();
                let mut l = String::new();
                // aynı renkteki komşu parçalar birleşir (Shiki de birleştiriyor)
                let mut cur: Option<(Color, String)> = None;
                for (style, text) in ranges {
                    let text = text.trim_end_matches('\n');
                    if text.is_empty() {
                        continue;
                    }
                    match &mut cur {
                        Some((c, t)) if *c == style.foreground => t.push_str(text),
                        _ => {
                            if let Some((c, t)) = cur.take() {
                                span(&mut l, c, &t);
                            }
                            cur = Some((style.foreground, text.to_owned()));
                        }
                    }
                }
                if let Some((c, t)) = cur {
                    span(&mut l, c, &t);
                }
                lines.push(l);
            }
        }
    }
    let body: Vec<String> = lines.into_iter().map(|l| format!("<span class=\"line\">{l}</span>")).collect();
    s.push_str(&body.join("\n"));
    s.push_str("</code></pre>\n");
    s
}

fn span(out: &mut String, c: Color, text: &str) {
    let _ = write!(out, "<span style=\"color:#{:02X}{:02X}{:02X}\">{}</span>", c.r, c.g, c.b, esc(text));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baslik_kimlikleri_github_slugger_gibi() {
        let r = render("## Var olan araçlar bu boşluğu doldurmuyor\n\n## İçindekiler\n\n## Tekrar\n\n## Tekrar\n");
        let ids: Vec<_> = r.headings.iter().map(|h| h.slug.as_str()).collect();
        assert_eq!(ids, ["var-olan-araçlar-bu-boşluğu-doldurmuyor", "i̇çindekiler", "tekrar", "tekrar-1"]);
        assert!(r.html.contains("<h2 id=\"tekrar-1\">Tekrar</h2>"));
    }

    #[test]
    fn kod_blogu_shiki_bicimi() {
        let r = render("```\nbrew install x\n```\n");
        assert!(r.html.contains("data-language=\"plaintext\"><code><span class=\"line\"><span>brew install x</span></span></code></pre>"));
        let b = render("```bash\ndocker ps\n```\n");
        assert!(b.html.contains("data-language=\"bash\""));
        assert!(b.html.contains("<span style=\"color:#"));
    }
}

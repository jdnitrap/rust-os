#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct HtmlElement {
    pub tag: alloc::string::String,
    pub text: alloc::string::String,
    pub attributes: alloc::vec::Vec<(alloc::string::String, alloc::string::String)>,
}

pub struct Browser {
    pub window_id: Option<WindowId>,
    pub url: alloc::string::String,
    pub html_content: alloc::string::String,
    pub rendered_lines: alloc::vec::Vec<alloc::string::String>,
    pub scroll_pos: usize,
    pub elements: alloc::vec::Vec<HtmlElement>,
}

impl Browser {
    pub fn new() -> Self {
        Browser {
            window_id: None,
            url: alloc::string::String::from("about:home"),
            html_content: alloc::string::String::new(),
            rendered_lines: alloc::vec::Vec::new(),
            scroll_pos: 0,
            elements: alloc::vec::Vec::new(),
        }
    }

    pub fn load_page(&mut self, url: &str) {
        self.url = alloc::string::String::from(url);
        self.rendered_lines.clear();
        self.elements.clear();
        self.scroll_pos = 0;

        if url.contains("about:home") || url == "about:home" {
            let html = r#"
<h1>RustOS Home</h1>
<p>Welcome to RustOS - a 40-week aggressive build project.</p>
<h2>Features</h2>
<ul>
<li>Multi-core SMP kernel</li>
<li>Deck GUI environment</li>
<li>Capability-based security</li>
<li>Generation-based system model</li>
</ul>
<p>Navigate to files or type URLs above.</p>
            "#;
            self.parse_html(html);
            self.render_html();
        } else if url.starts_with("/") {
            // Try to load from filesystem
            match vfs_read_all(url) {
                Some(data) => {
                    let content = core::str::from_utf8(&data).unwrap_or("<p>Binary file</p>");
                    self.parse_html(content);
                    self.render_html();
                }
                None => {
                    self.rendered_lines.push(alloc::string::String::from("404 Not Found"));
                    self.rendered_lines.push(alloc::string::String::from(url));
                }
            }
        } else {
            self.rendered_lines.push(alloc::string::String::from("=== 404 Not Found ==="));
            self.rendered_lines.push(alloc::format!("URL: {}", url));
        }
    }

    fn parse_html(&mut self, html: &str) {
        self.html_content = alloc::string::String::from(html);
        self.elements.clear();

        let mut pos = 0;
        let bytes = html.as_bytes();

        while pos < bytes.len() {
            // Find next tag
            if let Some(tag_start) = html[pos..].find('<') {
                let tag_abs_start = pos + tag_start;

                // Add text before tag
                if tag_abs_start > pos {
                    let text = &html[pos..tag_abs_start];
                    if !text.trim().is_empty() {
                        self.elements.push(HtmlElement {
                            tag: alloc::string::String::from("text"),
                            text: alloc::string::String::from(text.trim()),
                            attributes: alloc::vec::Vec::new(),
                        });
                    }
                }

                // Find tag end
                if let Some(tag_end) = html[tag_abs_start..].find('>') {
                    let tag_content = &html[(tag_abs_start + 1)..(tag_abs_start + tag_end)];

                    // Parse tag
                    if !tag_content.starts_with('/') {
                        let tag_name = tag_content.split_whitespace().next().unwrap_or("").to_lowercase();

                        // Handle different tags
                        match tag_name.as_str() {
                            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                                // Find closing tag
                                let closing_tag = alloc::format!("</{}>", tag_name);
                                if let Some(closing_pos) = html[(tag_abs_start + tag_end)..]
                                    .find(&closing_tag)
                                {
                                    let content_start = tag_abs_start + tag_end + 1;
                                    let content_end = tag_abs_start + tag_end + closing_pos;
                                    let content = &html[content_start..content_end];

                                    self.elements.push(HtmlElement {
                                        tag: alloc::string::String::from(&tag_name),
                                        text: alloc::string::String::from(content.trim()),
                                        attributes: alloc::vec::Vec::new(),
                                    });

                                    pos = content_end + closing_tag.len();
                                    continue;
                                }
                            }
                            "p" | "div" | "pre" | "code" => {
                                let closing_tag = alloc::format!("</{}>", tag_name);
                                if let Some(closing_pos) = html[(tag_abs_start + tag_end)..]
                                    .find(&closing_tag)
                                {
                                    let content_start = tag_abs_start + tag_end + 1;
                                    let content_end = tag_abs_start + tag_end + closing_pos;
                                    let content = &html[content_start..content_end];

                                    self.elements.push(HtmlElement {
                                        tag: alloc::string::String::from(&tag_name),
                                        text: alloc::string::String::from(content.trim()),
                                        attributes: alloc::vec::Vec::new(),
                                    });

                                    pos = content_end + closing_tag.len();
                                    continue;
                                }
                            }
                            "li" => {
                                let closing_tag = "</li>";
                                if let Some(closing_pos) = html[(tag_abs_start + tag_end)..]
                                    .find(closing_tag)
                                {
                                    let content_start = tag_abs_start + tag_end + 1;
                                    let content_end = tag_abs_start + tag_end + closing_pos;
                                    let content = &html[content_start..content_end];

                                    self.elements.push(HtmlElement {
                                        tag: alloc::string::String::from("li"),
                                        text: alloc::string::String::from(content.trim()),
                                        attributes: alloc::vec::Vec::new(),
                                    });

                                    pos = content_end + closing_tag.len();
                                    continue;
                                }
                            }
                            "ul" | "ol" => {
                                self.elements.push(HtmlElement {
                                    tag: alloc::string::String::from(&tag_name),
                                    text: alloc::string::String::new(),
                                    attributes: alloc::vec::Vec::new(),
                                });
                            }
                            "a" => {
                                // Parse href attribute
                                let mut href = "";
                                if let Some(href_start) = tag_content.find("href=\"") {
                                    if let Some(href_end) =
                                        tag_content[(href_start + 6)..].find('"')
                                    {
                                        href = &tag_content[(href_start + 6)..(href_start + 6 + href_end)];
                                    }
                                }

                                let closing_tag = "</a>";
                                if let Some(closing_pos) = html[(tag_abs_start + tag_end)..]
                                    .find(closing_tag)
                                {
                                    let content_start = tag_abs_start + tag_end + 1;
                                    let content_end = tag_abs_start + tag_end + closing_pos;
                                    let content = &html[content_start..content_end];

                                    let mut elem = HtmlElement {
                                        tag: alloc::string::String::from("a"),
                                        text: alloc::string::String::from(content.trim()),
                                        attributes: alloc::vec::Vec::new(),
                                    };
                                    elem.attributes.push((
                                        alloc::string::String::from("href"),
                                        alloc::string::String::from(href),
                                    ));

                                    self.elements.push(elem);

                                    pos = content_end + closing_tag.len();
                                    continue;
                                }
                            }
                            _ => {}
                        }
                    }

                    pos = tag_abs_start + tag_end + 1;
                } else {
                    break;
                }
            } else {
                // No more tags, add remaining text
                if pos < bytes.len() {
                    let text = &html[pos..];
                    if !text.trim().is_empty() {
                        self.elements.push(HtmlElement {
                            tag: alloc::string::String::from("text"),
                            text: alloc::string::String::from(text.trim()),
                            attributes: alloc::vec::Vec::new(),
                        });
                    }
                }
                break;
            }
        }
    }

    fn render_html(&mut self) {
        self.rendered_lines.clear();

        for elem in &self.elements {
            match elem.tag.as_str() {
                "h1" => {
                    self.rendered_lines.push(alloc::format!("▸ {}", elem.text));
                    self.rendered_lines.push(alloc::string::String::from(""));
                }
                "h2" => {
                    self.rendered_lines.push(alloc::format!("  ▸ {}", elem.text));
                    self.rendered_lines.push(alloc::string::String::from(""));
                }
                "h3" | "h4" | "h5" | "h6" => {
                    self.rendered_lines.push(alloc::format!("    • {}", elem.text));
                }
                "p" => {
                    // Word wrap at ~60 chars
                    let words: alloc::vec::Vec<&str> = elem.text.split_whitespace().collect();
                    let mut line = alloc::string::String::new();
                    for word in words {
                        if line.len() + word.len() + 1 > 60 {
                            self.rendered_lines.push(line.clone());
                            line.clear();
                        }
                        if !line.is_empty() {
                            line.push(' ');
                        }
                        line.push_str(word);
                    }
                    if !line.is_empty() {
                        self.rendered_lines.push(line);
                    }
                    self.rendered_lines.push(alloc::string::String::from(""));
                }
                "li" => {
                    self.rendered_lines.push(alloc::format!("  • {}", elem.text));
                }
                "code" | "pre" => {
                    self.rendered_lines.push(alloc::format!("  {}", elem.text));
                }
                "a" => {
                    let href = elem
                        .attributes
                        .iter()
                        .find(|(k, _)| k == "href")
                        .map(|(_, v)| v.as_str())
                        .unwrap_or("#");
                    self.rendered_lines.push(alloc::format!("  [LINK] {} -> {}", elem.text, href));
                }
                "ul" | "ol" => {
                    // Handled by li elements
                }
                "text" => {
                    if !elem.text.is_empty() {
                        self.rendered_lines.push(elem.text.clone());
                    }
                }
                _ => {}
            }
        }
    }

    pub fn handle_input(&mut self, ch: u8) {
        match ch {
            b'\n' => {
                let url_clone = self.url.clone();
                self.load_page(&url_clone);
            }
            b'\x08' => {
                if !self.url.is_empty() {
                    self.url.pop();
                }
            }
            ch if ch >= 32 && ch < 127 => {
                if self.url.len() < 256 {
                    self.url.push(ch as char);
                }
            }
            _ => {}
        }
    }

    pub fn scroll_up(&mut self) {
        if self.scroll_pos > 0 {
            self.scroll_pos -= 1;
        }
    }

    pub fn scroll_down(&mut self) {
        if self.scroll_pos + 20 < self.rendered_lines.len() {
            self.scroll_pos += 1;
        }
    }
}

static BROWSER: SpinLock<Option<Browser>> = SpinLock::new(None);

pub fn browser_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("Browser"),
        50,
        50,
        800,
        600,
    )?;

    let mut b = BROWSER.lock();
    *b = Some(Browser::new());

    if let Some(browser) = b.as_mut() {
        browser.window_id = Some(window_id);
        browser.load_page("about:home");
    }

    Some(window_id)
}

pub fn browser_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut Browser) -> R,
    R: Default,
{
    let mut b = BROWSER.lock();
    b.as_mut().map_or(R::default(), f)
}

pub fn browser_get<F, R>(f: F) -> R
where
    F: FnOnce(&Browser) -> R,
    R: Default,
{
    let b = BROWSER.lock();
    b.as_ref().map_or(R::default(), f)
}

pub extern "C" fn browser_main() {
    // Browser app thread - would handle GUI updates and events
    // For now, just initialize and let the Deck handle rendering
    if let Some(_wid) = browser_init() {
        loop {
            sleep_ticks(100);
        }
    }
}

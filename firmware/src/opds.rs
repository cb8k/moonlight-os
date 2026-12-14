//! Bounded OPDS/Atom feed parsing for online book discovery.

/// Maximum bytes accepted from one catalog page.
pub const OPDS_FEED_LIMIT_BYTES: usize = 64 * 1024;
/// Maximum EPUB entries retained from one user initiated search.
pub const OPDS_RESULT_LIMIT: usize = 12;
/// Maximum UTF-8 query accepted from the phone portal.
pub const OPDS_QUERY_LIMIT_BYTES: usize = 96;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpdsBook {
    pub id: String,
    pub title: String,
    pub author: String,
    pub download_url: String,
}

pub fn validate_query(query: &str) -> Result<&str, &'static str> {
    let query = query.trim();
    if query.is_empty() || query.len() > OPDS_QUERY_LIMIT_BYTES {
        return Err("请输入不超过 96 字节的书名或作者。");
    }
    if query.chars().any(char::is_control) {
        return Err("搜索词包含不支持的控制字符。");
    }
    Ok(query)
}

#[must_use]
pub fn gutenberg_search_url(query: &str) -> String {
    let mut encoded = String::with_capacity(query.len());
    for byte in query.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else if byte == b' ' {
            encoded.push('+');
        } else {
            use core::fmt::Write as _;
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    format!("https://www.gutenberg.org/ebooks/search.opds/?query={encoded}&start_index=1")
}

#[must_use]
pub fn is_allowed_gutenberg_epub_url(url: &str) -> bool {
    let Some(path) = url.strip_prefix("https://www.gutenberg.org/ebooks/") else {
        return false;
    };
    !path.is_empty()
        && !path.contains('@')
        && !path.contains('\\')
        && !path.contains('#')
        && !path.contains("..")
        && path.to_ascii_lowercase().contains(".epub")
}

pub fn parse_opds_feed(xml: &str) -> Result<Vec<OpdsBook>, &'static str> {
    if xml.len() > OPDS_FEED_LIMIT_BYTES {
        return Err("书目页面超过 64 KiB 限制。");
    }
    if !xml.trim_start().starts_with('<') {
        return Err("书目响应不是 XML。");
    }
    if find_tag(xml, "feed", 0).is_none() {
        return Err("响应不是 Atom OPDS 书目。");
    }

    let mut books = Vec::new();
    let mut cursor = 0;
    while books.len() < OPDS_RESULT_LIMIT {
        let Some(start) = find_tag(xml, "entry", cursor) else {
            break;
        };
        let content_start = after_tag(xml, start).ok_or("书目 entry 标签不完整。")?;
        let Some(end) = xml[content_start..].find("</entry>") else {
            return Err("书目 entry 缺少结束标签。");
        };
        let entry = &xml[content_start..content_start + end];
        cursor = content_start + end + "</entry>".len();

        let Some(title) = element_text(entry, "title") else {
            continue;
        };
        let title = truncate_utf8(title.trim(), 160);
        if title.is_empty() {
            continue;
        }
        let author = element_text(entry, "name")
            .map(|value| truncate_utf8(value.trim(), 96))
            .unwrap_or_default();
        let id = element_text(entry, "id")
            .map(|value| truncate_utf8(value.trim(), 128))
            .unwrap_or_default();
        let Some(download_url) = acquisition_url(entry) else {
            continue;
        };
        let download_url = resolve_gutenberg_url(&download_url);
        if !is_allowed_gutenberg_epub_url(&download_url) {
            continue;
        }
        books.push(OpdsBook {
            id,
            title,
            author,
            download_url,
        });
    }
    Ok(books)
}

fn find_tag(xml: &str, name: &str, from: usize) -> Option<usize> {
    let bytes = xml.as_bytes();
    let mut search = from;
    while search < bytes.len() {
        let relative = xml[search..].find('<')?;
        let start = search + relative;
        let mut name_start = start + 1;
        if bytes.get(name_start) == Some(&b'/') {
            name_start += 1;
        }
        if xml[name_start..].starts_with(name) {
            let boundary = bytes.get(name_start + name.len()).copied();
            if matches!(
                boundary,
                Some(b'>') | Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n')
            ) {
                return Some(start);
            }
        }
        search = start + 1;
    }
    None
}

fn after_tag(xml: &str, start: usize) -> Option<usize> {
    xml[start..].find('>').map(|end| start + end + 1)
}

fn element_text(xml: &str, name: &str) -> Option<String> {
    let start = find_tag(xml, name, 0)?;
    let content_start = after_tag(xml, start)?;
    let closing = format!("</{name}");
    let content_end = content_start + xml[content_start..].find(&closing)?;
    let raw = &xml[content_start..content_end];
    Some(decode_xml_text(raw))
}

fn decode_xml_text(raw: &str) -> String {
    let mut decoded = String::with_capacity(raw.len());
    let mut cursor = 0;
    while cursor < raw.len() {
        let remainder = &raw[cursor..];
        if remainder.starts_with('<') {
            if let Some(end) = remainder.find('>') {
                cursor += end + 1;
                continue;
            }
        }
        if remainder.starts_with('&') {
            if let Some(end) = remainder.find(';').filter(|end| *end <= 12) {
                let entity = &remainder[1..end];
                let replacement = match entity {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\x27'),
                    _ => entity
                        .strip_prefix("#x")
                        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                        .or_else(|| {
                            entity
                                .strip_prefix('#')
                                .and_then(|decimal| decimal.parse().ok())
                        })
                        .and_then(char::from_u32),
                };
                if let Some(character) = replacement {
                    decoded.push(character);
                    cursor += end + 1;
                    continue;
                }
            }
        }
        let Some(character) = remainder.chars().next() else {
            break;
        };
        decoded.push(character);
        cursor += character.len_utf8();
    }
    decoded
}

fn acquisition_url(entry: &str) -> Option<String> {
    let mut cursor = 0;
    while let Some(start) = find_tag(entry, "link", cursor) {
        let end = after_tag(entry, start)?;
        let tag = &entry[start..end];
        cursor = end;
        let attrs = attributes(tag);
        let rel = attrs.get("rel").map(String::as_str).unwrap_or_default();
        let mime = attrs.get("type").map(String::as_str).unwrap_or_default();
        if rel.contains("acquisition") && mime.to_ascii_lowercase().contains("epub") {
            if let Some(href) = attrs.get("href") {
                return Some(href.clone());
            }
        }
    }
    None
}

fn attributes(tag: &str) -> std::collections::BTreeMap<String, String> {
    let bytes = tag.as_bytes();
    let mut output = std::collections::BTreeMap::new();
    let mut cursor = 1;
    while cursor < bytes.len()
        && !matches!(bytes[cursor], b' ' | b'\t' | b'\r' | b'\n' | b'>' | b'/')
    {
        cursor += 1;
    }
    while cursor < bytes.len() {
        while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t' | b'\r' | b'\n' | b'/') {
            cursor += 1;
        }
        let key_start = cursor;
        while cursor < bytes.len()
            && !matches!(
                bytes[cursor],
                b'=' | b' ' | b'\t' | b'\r' | b'\n' | b'>' | b'/'
            )
        {
            cursor += 1;
        }
        if cursor == key_start {
            break;
        }
        let key = tag[key_start..cursor].to_ascii_lowercase();
        while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t' | b'\r' | b'\n') {
            cursor += 1;
        }
        if bytes.get(cursor) != Some(&b'=') {
            continue;
        }
        cursor += 1;
        while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t' | b'\r' | b'\n') {
            cursor += 1;
        }
        let Some(&quote @ (b'\x27' | b'"')) = bytes.get(cursor) else {
            continue;
        };
        cursor += 1;
        let value_start = cursor;
        while cursor < bytes.len() && bytes[cursor] != quote {
            cursor += 1;
        }
        if cursor >= bytes.len() {
            break;
        }
        output.insert(key, decode_xml_text(&tag[value_start..cursor]));
        cursor += 1;
    }
    output
}

fn resolve_gutenberg_url(href: &str) -> String {
    if href.starts_with("https://") {
        href.to_string()
    } else if href.starts_with("/ebooks/") {
        format!("https://www.gutenberg.org{href}")
    } else {
        format!("https://www.gutenberg.org/ebooks/{href}")
    }
}

fn truncate_utf8(value: &str, max_bytes: usize) -> String {
    if value.len() <= max_bytes {
        return value.to_string();
    }
    let mut end = max_bytes;
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    value[..end].to_string()
}

#[cfg(test)]
mod tests {
    use super::{
        gutenberg_search_url, is_allowed_gutenberg_epub_url, parse_opds_feed, validate_query,
        OPDS_RESULT_LIMIT,
    };

    const FEED: &str = concat!(
        "<?xml version=\"1.0\"?>\n",
        "<feed xmlns=\"http://www.w3.org/2005/Atom\">\n",
        "  <entry><id>urn:pg:11</id><title>爱丽丝 &amp; 朋友</title><author><name>Lewis Carroll</name></author>\n",
        "    <link rel=\"http://opds-spec.org/acquisition/open-access\" type=\"application/epub+zip\" href=\"/ebooks/11.epub3.images\"/>\n",
        "  </entry>\n",
        "  <entry><title>Unsafe</title><link rel=\"http://opds-spec.org/acquisition\" type=\"application/epub+zip\" href=\"https://www.gutenberg.org.evil.example/ebooks/2.epub\"/></entry>\n",
        "  <entry><title>No EPUB</title><link rel=\"alternate\" type=\"text/html\" href=\"https://www.gutenberg.org/ebooks/3\"/></entry>\n",
        "</feed>"
    );

    #[test]
    fn parses_open_access_epub_and_rejects_foreign_hosts() {
        let books = parse_opds_feed(FEED).unwrap();
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].title, "爱丽丝 & 朋友");
        assert_eq!(books[0].author, "Lewis Carroll");
        assert_eq!(
            books[0].download_url,
            "https://www.gutenberg.org/ebooks/11.epub3.images"
        );
    }

    #[test]
    fn bounds_query_and_encodes_it_for_one_page_search() {
        assert_eq!(validate_query("  月亮  ").unwrap(), "月亮");
        assert!(validate_query(&"书".repeat(40)).is_err());
        assert_eq!(
            gutenberg_search_url("Alice in Wonderland"),
            "https://www.gutenberg.org/ebooks/search.opds/?query=Alice+in+Wonderland&start_index=1"
        );
    }

    #[test]
    fn limits_catalog_entries_to_one_small_page() {
        let entries = (0..OPDS_RESULT_LIMIT + 4)
            .map(|index| format!("<entry><id>{index}</id><title>{index}</title><link rel=\"http://opds-spec.org/acquisition\" type=\"application/epub+zip\" href=\"/ebooks/{index}.epub\"/></entry>"))
            .collect::<String>();
        let feed = format!("<feed>{entries}</feed>");
        assert_eq!(parse_opds_feed(&feed).unwrap().len(), OPDS_RESULT_LIMIT);
    }

    #[test]
    fn epub_downloads_are_restricted_to_the_gutenberg_host_and_epub_path() {
        assert!(is_allowed_gutenberg_epub_url(
            "https://www.gutenberg.org/ebooks/11.epub.images"
        ));
        assert!(!is_allowed_gutenberg_epub_url(
            "http://www.gutenberg.org/ebooks/11.epub"
        ));
        assert!(!is_allowed_gutenberg_epub_url(
            "https://www.gutenberg.org.evil/ebooks/11.epub"
        ));
        assert!(!is_allowed_gutenberg_epub_url(
            "https://www.gutenberg.org/ebooks/../secret.epub"
        ));
    }
}

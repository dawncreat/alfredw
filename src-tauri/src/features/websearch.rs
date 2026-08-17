use crate::settings::WebSearch;
use crate::types::{Action, Icon, ResultItem};

/// Detects strings the user probably means as URLs.
pub fn as_url(query: &str) -> Option<String> {
    let q = query.trim();
    if q.contains(' ') || q.len() < 4 {
        return None;
    }
    if q.starts_with("http://") || q.starts_with("https://") {
        return Some(q.to_string());
    }
    if q.starts_with("www.") {
        return Some(format!("https://{q}"));
    }
    // domain-like: at least one dot with a plausible TLD
    if let Some(dot) = q.rfind('.') {
        let tld = &q[dot + 1..];
        let tld = tld.split('/').next().unwrap_or("");
        if tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()) && !q.contains("..") {
            let host = q.split('/').next().unwrap_or("");
            if host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
                return Some(format!("https://{q}"));
            }
        }
    }
    None
}

fn make_item(search: &WebSearch, term: &str, score: i64) -> ResultItem {
    let encoded = urlencoding::encode(term).to_string();
    let url = search.url.replace("{query}", &encoded);
    ResultItem {
        id: format!("web:{}:{}", search.keyword, term),
        title: search.title.replace("{query}", term),
        subtitle: url.clone(),
        icon: Icon::builtin("web"),
        category: "web".into(),
        action: Action::OpenUrl { url },
        score,
        autocomplete: None,
    }
}

/// Keyword-triggered searches: "yt cats" -> search YouTube for cats.
pub fn keyword_matches(searches: &[WebSearch], query: &str) -> Vec<ResultItem> {
    let mut items = vec![];
    for search in searches.iter().filter(|s| s.enabled) {
        if let Some(rest) = query.strip_prefix(&search.keyword) {
            if let Some(term) = rest.strip_prefix(' ') {
                let term = term.trim();
                if !term.is_empty() {
                    items.push(make_item(search, term, 900));
                }
            } else if rest.is_empty() {
                // Bare keyword: hint row inviting a term.
                items.push(ResultItem {
                    id: format!("webhint:{}", search.keyword),
                    title: search.title.replace("{query}", "..."),
                    subtitle: format!("Type '{} <term>' to search", search.keyword),
                    icon: Icon::builtin("web"),
                    category: "web".into(),
                    action: Action::Nothing,
                    score: 350,
                    autocomplete: Some(format!("{} ", search.keyword)),
                });
            }
        }
    }
    items
}

/// Fallback searches offered when nothing else matches the query.
pub fn fallbacks(searches: &[WebSearch], query: &str) -> Vec<ResultItem> {
    searches
        .iter()
        .filter(|s| s.enabled && s.is_fallback)
        .enumerate()
        .map(|(i, s)| make_item(s, query, 10 - i as i64))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_urls() {
        assert_eq!(as_url("https://example.com"), Some("https://example.com".into()));
        assert_eq!(as_url("www.rust-lang.org"), Some("https://www.rust-lang.org".into()));
        assert_eq!(as_url("github.com/tauri-apps"), Some("https://github.com/tauri-apps".into()));
        assert_eq!(as_url("hello world"), None);
        assert_eq!(as_url("2+2"), None);
    }
}

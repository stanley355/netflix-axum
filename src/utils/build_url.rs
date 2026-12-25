pub fn build_url(domain: &str, path: &str, query_string: &str) -> String {
    let base = domain.trim_end_matches('/');
    let path = path.trim_start_matches('/');
    if query_string.is_empty() {
        format!("{base}/{path}")
    } else {
        format!("{base}/{path}?{query_string}")
    }
}

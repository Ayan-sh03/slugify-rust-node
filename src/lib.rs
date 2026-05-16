use napi_derive::napi;

/// Convert a string into a URL-friendly slug.
#[napi]
pub fn slugify(input: String) -> String {
    input
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
}

/// Slugify many strings at once (shows Vec interop).
#[napi]
pub fn slugify_many(inputs: Vec<String>) -> Vec<String> {
    inputs.into_iter().map(slugify).collect()
}

/// Async version — returns a Promise in JS.
#[napi]
pub async fn slugify_async(input: String) -> String {
    slugify(input)
}

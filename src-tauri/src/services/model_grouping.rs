//! Model Grouping Engine - classifies AI models into functional groups
//!
//! Groups: auto (flagship/reasoning), code (worker), fast (lightweight), other (fallback)

use crate::database::dao::ApiEntry;
use std::collections::HashMap;

/// Classifies a single model name into one of the 4 groups.
/// Returns "auto", "code", "fast", or "other".
pub fn classify_model(model_name: &str) -> String {
    let lower = model_name.to_lowercase();

    // Priority 1: auto group - strongest reasoning / flagship patterns
    let auto_patterns = [
        "opus", "pro", "ultra", "o1-", "o2-", "o3-", "o4-",
        "deepseek-reasoner", "deepseek-r1", "r1",
        "claude-3-opus", "claude-4-opus",
        "gpt-4.1", "gpt-4.5",
        "gemini-2.5-pro", "gemini-2.5-pro",
        "gemini-2.0-ultra",
    ];
    for p in &auto_patterns {
        if lower.contains(p) {
            return "auto".to_string();
        }
    }

    // Priority 2: code group - strong worker tier
    let code_patterns = [
        "sonnet", "gpt-4o", "gpt-4.1-mini", "gpt-4.1",
        "claude-3-sonnet", "claude-3.5-sonnet", "claude-4-sonnet",
        "gemini-2.5-flash", "gemini-2.0-flash", "gemini-2.0-flash-lite",
        "gemini-1.5-pro", "gemini-1.5-flash",
    ];
    for p in &code_patterns {
        if lower.contains(p) {
            return "code".to_string();
        }
    }

    // Priority 3: fast group - lightweight / cheap / quick
    let fast_patterns = [
        "mini", "flash", "haiku", "haiku-3", "haiku-3.5",
        "distilled", "3.5-turbo", "4o-mini", "gpt-4o-mini",
        "claude-3-haiku", "claude-3.5-haiku",
        "gemini-1.5-flash", "gemini-1.5-flash-8b",
        "gemini-pro", "gemini-pro-dev-api",
    ];
    for p in &fast_patterns {
        if lower.contains(p) {
            return "fast".to_string();
        }
    }

    // Priority 4: other - fallback for unknown models
    "other".to_string()
}

/// Classifies a vector of API entries into a HashMap grouped by their model classification.
pub fn classify_models(entries: &[ApiEntry]) -> HashMap<String, Vec<ApiEntry>> {
    let mut groups: HashMap<String, Vec<ApiEntry>> = HashMap::new();

    // Initialize all groups
    groups.insert("auto".to_string(), Vec::new());
    groups.insert("code".to_string(), Vec::new());
    groups.insert("fast".to_string(), Vec::new());
    groups.insert("other".to_string(), Vec::new());

    for entry in entries {
        let group = classify_model(&entry.model);
        // Use entry's group_name if set, otherwise use classification
        let target_group = if entry.group_name.is_some() {
            entry.group_name.clone().unwrap_or(group)
        } else {
            group
        };
        groups
            .entry(target_group)
            .or_insert_with(Vec::new)
            .push(entry.clone());
    }

    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_auto() {
        assert_eq!(classify_model("o1-preview"), "auto");
        assert_eq!(classify_model("o1-mini"), "auto"); // "o1-" matches auto before "mini" matches fast
        assert_eq!(classify_model("deepseek-reasoner"), "auto");
        assert_eq!(classify_model("claude-3-opus"), "auto");
        assert_eq!(classify_model("gemini-2.5-pro"), "auto");
        assert_eq!(classify_model("gpt-4.1"), "auto");
        assert_eq!(classify_model("gpt-4.5-preview"), "auto");
    }

    #[test]
    fn test_classify_code() {
        assert_eq!(classify_model("sonnet"), "code");
        assert_eq!(classify_model("gpt-4o"), "code");
        assert_eq!(classify_model("claude-3-sonnet"), "code");
        assert_eq!(classify_model("gemini-2.5-flash"), "code");
    }

    #[test]
    fn test_classify_fast() {
        assert_eq!(classify_model("haiku"), "fast");
        assert_eq!(classify_model("4o-mini"), "fast");
        assert_eq!(classify_model("3.5-turbo"), "fast");
    }

    #[test]
    fn test_classify_other() {
        assert_eq!(classify_model("unknown-model"), "other");
        assert_eq!(classify_model("xyz123"), "other");
        assert_eq!(classify_model("o1"), "other"); // "o1" alone doesn't match "o1-"
    }

    #[test]
    fn test_classify_precedence() {
        // auto patterns checked first, then code, then fast
        assert_eq!(classify_model("gpt-4o"), "code"); // "gpt-4o" in code patterns
        assert_eq!(classify_model("gpt-4o-mini"), "code"); // "gpt-4o" matches code before "mini" matches fast
        assert_eq!(classify_model("o1-mini"), "auto"); // "o1-" matches auto first
        assert_eq!(classify_model("claude-3.5-sonnet"), "code");
    }

    #[test]
    fn test_classify_models_empty() {
        let groups = classify_models(&[]);
        assert_eq!(groups.get("auto").unwrap().len(), 0);
        assert_eq!(groups.get("code").unwrap().len(), 0);
        assert_eq!(groups.get("fast").unwrap().len(), 0);
        assert_eq!(groups.get("other").unwrap().len(), 0);
    }
}

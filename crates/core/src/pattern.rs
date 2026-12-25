/// Compares one name with a pattern in which `*` stands for any letters. Never reaches into another folder.
pub fn matches(pattern: &str, name: &str, ignore_case: bool) -> bool {
    let (pattern, name) = if ignore_case { (pattern.to_lowercase(), name.to_lowercase()) } else { (pattern.into(), name.into()) };
    let mut parts = pattern.split('*');
    let Some(mut rest) = name.strip_prefix(parts.next().unwrap_or("")) else { return false };
    let parts: Vec<&str> = parts.collect();
    let Some((last, middle)) = parts.split_last() else { return rest.is_empty() };
    for part in middle {
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    rest.ends_with(last)
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn patterns() {
        for (p, n) in [("a", "a"), ("*", ""), ("*", "abc"), ("Profile *", "Profile 12"), ("*.*", "x.default"), ("a*b*c", "a1b2bc"), ("*.PNG", "a.png")] {
            assert!(matches(p, n, true), "{p} {n}");
        }
        for (p, n) in [("a", "ab"), ("a", ""), ("Profile *", "Default"), ("*.*", "x"), ("a*a", "a"), ("*b*b", "ab"), ("", "a")] {
            assert!(!matches(p, n, true), "{p} {n}");
        }
        assert!(!matches("*.PNG", "a.png", false));
    }
}

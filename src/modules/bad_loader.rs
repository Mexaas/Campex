use std::fs;
use std::collections::HashSet;
use std::sync::LazyLock;

pub static BAD_WORDS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    fs::read_to_string("src/assets/badwords.txt")
        .unwrap_or_default()
        .lines()
        .map(|line| line.trim().to_lowercase())
        .filter(|line| !line.is_empty())
        .collect()
});

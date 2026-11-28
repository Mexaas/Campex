use serenity::all::{Message};
use crate::modules;

pub async fn run(message: &Message) -> Vec<String> {
    let filtered_content: Vec<String> = message.content.to_lowercase()
        .split_whitespace()
        .map(|word| {
            let trimmed_word = word.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
                .to_lowercase();
                
            if modules::bad_loader::BAD_WORDS.contains(&trimmed_word) {
                let char_count: usize = trimmed_word.chars().count();

                if char_count <= 3 {
                    "*".repeat(char_count)
                } else {
                    let word_chars: Vec<char> = trimmed_word.chars().collect();
                    let prefix: String = word_chars[..3].iter().collect();

                    let stars = "*".repeat(char_count - 3);
                    format!("{}{}", prefix, stars)
                }
            } else {
                word.to_string() 
            }
        })
        .collect();
    filtered_content
}

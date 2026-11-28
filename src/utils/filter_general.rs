use serenity::all::{Message};

pub async fn run(message: &Message) -> Vec<String> {
    let filtered_content: Vec<String> = message.content.to_lowercase()
        .split_whitespace()
        .filter_map(|word| {
            let trimmed_word = word.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
                .to_lowercase();

            match trimmed_word.as_str() {
                "правила" => Some(trimmed_word),
                _ => None
            }
        })
        .collect();
    filtered_content
}


use serenity::all::{Context, CreateMessage, Message};
use std::time::Duration;

pub async fn run(ctx: &Context, message: &Message) -> Result<(), serenity::Error> {
    let builder = CreateMessage::new()
        .content(format!("<@{}>, для просмотра правил у нас есть команда ` /правила `", message.author.id));

    match message.channel_id.send_message(&ctx.http, builder).await {
        Ok(message) => {
            tokio::time::sleep(Duration::from_secs(10)).await;
            
            if let Err(why) = message.delete(&ctx.http).await {
                println!("Backend user_commands::rules::run_message delete_message error => {why:?}");
            }
        }
        Err(why) => {
            println!("Backend user_commands::rules::run_message error => {why:?}")
        }
    }
    Ok(())
}


mod user_commands;
mod admin_commands;
mod modules;
mod handler;
mod utils;
mod buttons;
mod handlers;
use std::env;

use serenity::prelude::*;
use handler::Handler;

#[tokio::main]
async fn main() {
    let token = env::var("DISCORD_TOKEN").expect("Token not found");
    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_VOICE_STATES
        | GatewayIntents::GUILDS;

    let mut client = Client::builder(&token, intents)
            .event_handler(Handler)
            .await
            .expect("Error creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}

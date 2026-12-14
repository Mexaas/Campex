use serenity::async_trait;
use serenity::all::{
    Ready,
    Member, 
    Message, 
    VoiceState,
    Interaction,
};
use serenity::prelude::*;

use crate::user_commands;
use crate::admin_commands;
use crate::modules;
use crate::utils;
use crate::handlers;

pub struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        utils::set_activity::run(&ctx);
        utils::create_commands::run(&ctx).await;
        println!("Bot is ready => {}", ready.user.name);
    }
    async fn interaction_create(&self, ctx: Context, body: Interaction) {
        if let Interaction::Component(component) = &body {
            if let Err(why) = handlers::buttons::ButtonRouter::handle(&ctx, &component).await {
                println!("component interaction: ButtonRouter error => {why:?}");
            }
        }

        if let Interaction::Command(command) = &body {
            let result = match command.data.name.as_str() {
                "automod_create" => admin_commands::automod::run(&ctx, &command).await,
                "ban_command" => admin_commands::ban::run(&ctx, &command).await,
                "unban_command" => admin_commands::unban::run(&ctx, &command).await,
                "create_verify_command" => admin_commands::set_verify::run(&ctx, &command).await,
                "rules_command" => user_commands::rules::run(&ctx, &command).await,
                "help_command" => user_commands::help::run(&ctx, &command).await,
                "new_text_command" => admin_commands::add_text::run(&ctx, &command).await,
                "mute_command" => admin_commands::mute::run(&ctx, &command).await,
                "unmute_command" => admin_commands::unmute::run(&ctx, &command).await,
                _ => {
                    println!("interaction: Unknown command => {}", command.data.name);
                    Ok(())
                }
            };
            if let Err(why) = result {
                println!("interaction: Interaction ident error => {why:?}");
            }
        }
    }
    async fn guild_member_addition(&self, ctx: Context, member: Member) {
        if let Err(why) = utils::announce_admins::run(&ctx, &member).await {
            println!("utils::announce_admins::run error => {why:?}");
        }

        if let Err(why) = modules::user_join::run(&ctx, &member).await {
            println!("modules::user_join::run error => {why:?}");
        }
    }
    async fn voice_state_update(&self, ctx: Context, old: Option<VoiceState>, new: VoiceState) {
        if let Err(why) = modules::create_voice::run(&ctx, &new, old.as_ref()).await {
            println!("modules::create_voice::run error => {why:?}");
        }
    }
    async fn message(&self, ctx: Context, message: Message) {
        if message.author.bot {
            return;
        }
        if let Err(why) = utils::is_spammer::run(&ctx, &message).await {
            println!("utils::is_spammer::run event error => {why:?}");
        }
        let filtered_general: Vec<String> = utils::filter_general::run(&message).await;
        let filtered_content: Vec<String> = utils::filter_content::run(&message).await;

        if filtered_content.iter().any(|word| word.contains("*")) {
            if let Err(why) = modules::chat_mod::run(&ctx, &message, &filtered_content).await {
                println!("modules::chat_mod::run error => {why:?}");
            }
        }
        if filtered_general.first().is_some() {
            if let Err(why) = modules::rules_hint::run(&ctx, &message).await {
                println!("modules::rules_hint::run error => {why:?}");
            }
        }
    }
}

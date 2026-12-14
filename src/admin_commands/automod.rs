use serenity::all::{
    Context,
    CommandInteraction,
    CreateInteractionResponse,
    CreateInteractionResponseMessage
};
use crate::modules;

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    if let Some(guild_id) = command.guild_id {
        if let Err(why) = modules::automod::run(ctx, guild_id).await {
            println!("admin_commands::automod::run error => {why:?}");
        }
    }
    let builder = CreateInteractionResponseMessage::new()
        .content("# :white_check_mark: Автомод\n:black_small_square: Автомод успешно установлен")
        .ephemeral(true);
    let response = CreateInteractionResponse::Message(builder);

    if let Err(why) = command.create_response(&ctx.http, response).await {
        println!("admin_commands::automod::run error response => {why:?}");
    }

    Ok(())
}

use serenity::model::application::{CommandInteraction, CommandDataOptionValue};
use serenity::builder::{CreateMessage, CreateInteractionResponse, CreateInteractionResponseMessage};
use serenity::all::{CreateAllowedMentions};
use serenity::prelude::*;

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    let mut text: &str = "";

    let option_text = command.data.options.iter()
        .find(|opt| opt.name == "new_text");
    if let Some(option) = option_text {
         if let CommandDataOptionValue::String(value) = &option.value {
            text = value.as_str();
         }
    }
    let ephemeral_builder = CreateInteractionResponseMessage::new()
        .content("# :inbox_tray: Успех!\nТекст ` успешно ` создан")
        .ephemeral(true);
    command.create_response(&ctx.http, CreateInteractionResponse::Message(ephemeral_builder)).await?;

    let main_builder = CreateMessage::new()
        .content(format!("{}", text))
        .allowed_mentions(
            CreateAllowedMentions::new()
                .all_roles(false)
                .everyone(true)
        );
    if let Err(why) = command.channel_id.send_message(&ctx.http, main_builder).await {
        println!("Backend modules::add_text::run send_message error => {why:?}");

        return Err(why);
    }
    Ok(())
}

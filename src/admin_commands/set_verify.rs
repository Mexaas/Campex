use serenity::all::{
    Context,
    CreateMessage,
    CreateButton,
    ButtonStyle,
    ReactionType,
    CommandInteraction,
    CreateInteractionResponse,
    CreateInteractionResponseMessage
};

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    let message_builder = CreateMessage::new()
        .content(format!("# :bell: Верификация\n- Получите доступ к ` функционалу ` сервера, нажав на кнопку снизу"))
        .button(
            CreateButton::new("verify_button")
                .custom_id("VERIFY_BUTTON")
                .style(ButtonStyle::Success)
                .emoji(ReactionType::Unicode(String::from("◻️")))
        );

    let interaction_builder = CreateInteractionResponseMessage::new()
        .content("# :white_check_mark: Успех\n- Вы ` успешно ` установили ` роутер верификаций `")
        .ephemeral(true);
    let response = CreateInteractionResponse::Message(interaction_builder);
    if let Err(why) = command.create_response(&ctx.http, response).await {
        println!("admin_commands::set_verify::run create_response error => {why:?}");
    }

    if let Err(why) = command.channel_id.send_message(&ctx.http, message_builder).await {
        println!("admin_commands::set_verify::run create_message error => {why:?}");
    }

    Ok(())
}

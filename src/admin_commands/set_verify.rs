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
        .content(
r#"
# :flag_ru: Верификация
▪️ Добро пожаловать в IT и игровое сообщество! Здесь можно общаться с единомышленниками, находить тиммейтов и делиться опытом.
▪️ Нажимая кнопку ниже, вы подтверждаете ознакомление и соглашаетесь с правилами сервера (`/правила`).
▪️ Для навигации и просмотра всех доступных функций бота используйте команду `/помощь`.

# :flag_us: Verification
▪️ Welcome to our IT and gaming community! Chat with like-minded people, find teammates, and share your experience.
▪️ By clicking the button below, you confirm that you have read and agreed to the server rules (`/rules`).
▪️ Use the `/help` command to navigate the server and explore all available bot features.
"#
        )
        .button(
            CreateButton::new("verify_button")
                .custom_id("VERIFY_BUTTON")
                .style(ButtonStyle::Success)
                .emoji(ReactionType::Unicode(String::from("🔓")))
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

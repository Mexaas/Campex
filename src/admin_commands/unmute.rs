use serenity::all::{
    Context,
    CommandInteraction,
    CreateInteractionResponseMessage,
    CreateInteractionResponse,
    CommandDataOptionValue,
    EditMember,
    UserId,
    CreateMessage
};

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    let mut target_user: Option<UserId> = None;

    for option in &command.data.options {
        match option.name.as_str() {
            "target_user" => {
                if let CommandDataOptionValue::User(val) = option.value {
                    target_user = Some(val);
                }
            }
            _ => {}
        }
    }
    let target_user = target_user.unwrap();
    let edit = EditMember::new()
        .enable_communication();

    let Some(guild_id) = command.guild_id else {
        return Ok(());
    };
    if let Err(why) = guild_id.edit_member(&ctx.http, target_user, edit).await {
        println!("Backend modules::unmute::run edit_member error => {why:?}");
    }
    let dm_builder = CreateMessage::new()
        .content(format!("# :loud_sound: Вам вернули звук\n:black_small_square: Вам вернул звук модератор: <@{}>", command.user.id));
    if let Err(why) = target_user.dm(&ctx.http, dm_builder).await {
        println!("Backend modules::mute::run dm_send error => {why:?}");
    }

    let builder = CreateInteractionResponseMessage::new()
        .content(format!("# :unlock: Действие с <@{}>\n- Блокировка чата ` снята ` с участника", target_user))
        .ephemeral(true);

    let response = CreateInteractionResponse::Message(builder);
    if let Err(why) = command.create_response(&ctx.http, response).await {
        println!("Backend modules::unmute::run create_response error => {why:?}");
    }

    Ok(())
}


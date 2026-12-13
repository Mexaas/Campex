use serenity::all::{
    Context,
    CommandInteraction,
    CreateInteractionResponseMessage,
    CreateInteractionResponse,
    CommandDataOptionValue,
    EditMember,
    ChannelId,
    UserId,
    RoleId,
    CreateMessage
};

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    let access_roles: [RoleId; 3] = [
        RoleId::new(1579740592571678851),
        RoleId::new(1579740017671016528),
        RoleId::new(1576176060981182584)
    ];
    let log_channels: [ChannelId; 1] = [
        ChannelId::new(1576189546784231494)
    ];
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

    if let Some(guild_id) = command.guild_id {
        if let Some(member) = &command.member {
            for role_id in &member.roles {
                if !access_roles.contains(role_id) {
                    let no_builder = CreateInteractionResponseMessage::new()
                        .content("# :x: Ошибка\n:black_small_square: У вас недостаточно прав. Команда доступна от ` Low access `")
                        .ephemeral(true);

                    let response = CreateInteractionResponse::Message(no_builder);

                    if let Err(why) = command.create_response(&ctx.http, response).await {
                        println!("admin_commands::unmute::run no_access error => {why:?}");
                    }

                    return Ok(());
                }
            }
        }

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

        for log_channel in log_channels {
            let builder = CreateMessage::new()
                .content(format!("# :microphone2: Логирование действий\nМодератор {} включил звук участнику {}", command.user.id, target_user));

            if let Err(why) = log_channel.send_message(&ctx.http, builder).await {
                println!("admin_commands::unmute::run log_channel send error => {why:?}");
            }
        }
    };
    Ok(())
}


use serenity::all::{
    Context,
    CommandInteraction,
    CreateInteractionResponseMessage,
    CreateInteractionResponse,
    CommandDataOptionValue,
    Timestamp,
    EditMember,
    UserId,
    RoleId,
    ChannelId,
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
    let mut reason: Option<String> = None;
    let mut duration: Option<i64> = None;

    for option in &command.data.options {
        match option.name.as_str() {
            "target_user" => {
                if let CommandDataOptionValue::User(val) = option.value {
                    target_user = Some(val);
                }
            }
            "reason" => {
                if let CommandDataOptionValue::String(ref val) = option.value {
                    reason = Some(val.clone());
                }
            }
            "duration" => {
                if let CommandDataOptionValue::Integer(val) = option.value {
                    duration = Some(val);
                }
            }
            _ => {}
        }
    }
    let target_user = target_user.unwrap();
    if command.user.id == target_user {
        let builder = CreateInteractionResponseMessage::new()
            .content("# ❌ Ошибка\nНельзя ` применить ` эту команду к самому себе!")
            .ephemeral(true);

        if let Err(why) = command.create_response(&ctx.http, CreateInteractionResponse::Message(builder)).await {
            println!("Backend modules::mute::run create_response error => {why:?}");
        }
        return Ok(());
    }

    if let Some(guild_id) = command.guild_id {
        if let Some(member) = &command.member {
            for role_id in &member.roles {
                if !access_roles.contains(role_id) {
                    let no_builder = CreateInteractionResponseMessage::new()
                        .content("# :x: Ошибка\n:black_small_square: У вас недостаточно прав. Команда доступна от ` Low access `")
                        .ephemeral(true);

                    let response = CreateInteractionResponse::Message(no_builder);

                    if let Err(why) = command.create_response(&ctx.http, response).await {
                        println!("admin_commands::mute::run no_access error => {why:?}");
                    }

                    return Ok(());
                }
            }
        }
        let reason = reason.unwrap_or_else(|| "Нет".to_string());
        let duration = duration.unwrap();
        let duration_secs = duration * 60;
        let unix_time = chrono::Utc::now().timestamp() + duration_secs;
        let until = Timestamp::from_unix_timestamp(unix_time).expect("Unknown timestamp");

        let edit = EditMember::new()
            .disable_communication_until_datetime(until)
            .disconnect_member()
            .audit_log_reason(&reason);

        if let Err(why) = guild_id.edit_member(&ctx.http, target_user, edit).await {
            println!("Backend modules::mute::run edit_member error => {why:?}");
        }
        let dm_builder = CreateMessage::new()
            .content(format!("# :mute: Вам отключили звук\n:black_small_square: Вам отключил звук модератор: <@{}>, по причине: ` {} `", command.user.id, reason));
        if let Err(why) = target_user.dm(&ctx.http, dm_builder).await {
            println!("Backend modules::mute::run dm_send error => {why:?}");
        }

        let builder = CreateInteractionResponseMessage::new()
            .content(format!("# :lock: Действие с <@{}>\nУчастник был ` заглушён `, по причине: ` {} `\nДлительность: ` {} ` минут", target_user, reason, duration))
            .ephemeral(true);

        let response = CreateInteractionResponse::Message(builder);
        if let Err(why) = command.create_response(&ctx.http, response).await {
            println!("Backend modules::mute::run create_response [2] error => {why:?}");
        }

        for log_channel in log_channels {
            let builder = CreateMessage::new()
                .content(format!("# :microphone2: Логирование действий\nМодератор {} выключил звук участнику {}, по причине ` {} `, на ` {} ` минут", command.user.id, target_user, reason, duration));

            if let Err(why) = log_channel.send_message(&ctx.http, builder).await {
                println!("admin_commands::mute::run log_channel send error => {why:?}");
            }
        }
    };

    Ok(())
}

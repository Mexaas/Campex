use serenity::all::{
    Context,
    CommandInteraction,
    UserId,
    RoleId,
    CreateMessage,
    ChannelId,
    CommandDataOptionValue,
    CreateInteractionResponse,
    CreateInteractionResponseMessage
};

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    let log_channels: [ChannelId; 1] = [
        ChannelId::new(1576189546784231494)
    ];

    let access_roles: [RoleId; 2] = [
        RoleId::new(1579740592571678851),
        RoleId::new(1579740017671016528)
    ];

    let remove_roles: [RoleId; 5] = [
        RoleId::new(1576176120976506920),
        RoleId::new(1576176219026624512),
        RoleId::new(1576176060981182584),
        RoleId::new(1579740017671016528),
        RoleId::new(1579740592571678851)
    ];
    let add_roles: [RoleId; 1] = [
        RoleId::new(1579775370809573477)
    ];
    let mut target_user: Option<UserId> = None;
    let mut reason: &str = "Нет";
    
    for option in &command.data.options {
        match option.name.as_str() {
            "target_user" => {
                if let CommandDataOptionValue::User(value) = option.value {
                    target_user = Some(value);
                }
            },
            "reason" => {
                if let CommandDataOptionValue::String(ref value) = option.value {
                    reason = value;
                }
            }
            _ => {}
        }
    }

    if let Some(target_user_id) = target_user {
        if command.user.id == target_user_id {
            let myself_builder = CreateInteractionResponseMessage::new()
                .content("# :x: Ошибка\nВы не можете заблокировать самого себя")
                .ephemeral(true);
            let response = CreateInteractionResponse::Message(myself_builder);

            if let Err(why) = command.create_response(&ctx.http, response).await {
                println!("admin_commands::ban::run create_response_myself error => {why:?}");
            }
            return Ok(());
        }
        if let Some(guild_id) = command.guild_id {
            if let Some(member) = &command.member {
                for role_id in &member.roles {
                    if !access_roles.contains(role_id) {
                        let no_builder = CreateInteractionResponseMessage::new()
                            .content("# :x: Ошибка\n:black_small_square: У вас недостаточно прав. Команда доступна от ` Mid access `")
                            .ephemeral(true);

                        let response = CreateInteractionResponse::Message(no_builder);

                        if let Err(why) = command.create_response(&ctx.http, response).await {
                            println!("admin_commands::ban::run no_access error => {why:?}");
                        }

                        return Ok(());
                    }
                }
            }

            if let Ok(user) = guild_id.member(&ctx.http, target_user_id).await {
                let success_builder = CreateInteractionResponseMessage::new()
                    .content(
                        format!("# :satellite: Блокировка\nПользователь <@{}> был заблокирован по причине: ` {} `", user.user.id, reason)
                    )
                    .ephemeral(true);
                let response = CreateInteractionResponse::Message(success_builder);

                if let Err(why) = command.create_response(&ctx.http, response).await {
                    println!("admin_commands::ban::run create_response error => {why:?}");
                }

                for remove_role in remove_roles {
                    if let Err(why) = user.remove_role(&ctx.http, remove_role).await {
                        println!("admin_commands::ban::run remove_role error => {why:?}");
                    }
                }
                for add_role in add_roles {
                    if let Err(why) = user.add_role(&ctx.http, add_role).await {
                        println!("admin_commands::ban::run add_role error => {why:?}");
                    }
                }

                let dm_builder = CreateMessage::new()
                    .content(format!("# :lock: Вы были заблокированы\n:black_small_square: Вас заблокировал модератор: <@{}>, по причине: ` {} `\n:black_small_square: Вам доступен только один текстовый канал, с подробной информацией", command.user.id, reason));
                if let Err(why) = target_user_id.dm(&ctx.http, dm_builder).await {
                    println!("Backend modules::mute::run dm_send error => {why:?}");
                }

                for log_channel in log_channels {
                    let builder = CreateMessage::new()
                        .content(format!("# :microphone2: Логирование действий\nМодератор {} заблокировал участника {}, по причине ` {} `", command.user.id, user.user.id, reason));

                    if let Err(why) = log_channel.send_message(&ctx.http, builder).await {
                        println!("admin_commands::ban::run log_channel send error => {why:?}");
                    }
                }
            }
        }
    }
    Ok(())
}

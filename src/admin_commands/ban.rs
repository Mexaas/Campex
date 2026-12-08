use serenity::all::{
    Context,
    CommandInteraction,
    UserId,
    RoleId,
    CommandDataOptionValue,
    CreateInteractionResponse,
    CreateInteractionResponseMessage
};

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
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

    if let Some(option) = command.data.options.iter().find(|opt| opt.name == "target_user") {
        if let CommandDataOptionValue::User(val) = option.value {
            target_user = Some(val);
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
            if let Ok(user) = guild_id.member(&ctx.http, target_user_id).await {
                let success_builder = CreateInteractionResponseMessage::new()
                    .content(
                        format!("# :satellite: Блокировка\nПользователь <@{}> был заблокирован", user.user.id)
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
            }
        }
    }
    Ok(())
}

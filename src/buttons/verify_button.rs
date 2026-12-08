use serenity::all::{
    RoleId,
    Context,
    ComponentInteraction,
    CreateInteractionResponse,
    CreateInteractionResponseMessage
};

pub async fn run(ctx: &Context, component: &ComponentInteraction) -> Result<(), serenity::Error> {
    let new_roles_id: [RoleId; 2] = [
        RoleId::new(1576176219026624512), // access role
        RoleId::new(1574134757997158540)  // guest role
    ];
    let delete_roles_id: [RoleId; 1] = [
        RoleId::new(1576176120976506920)  // unverified role
    ];

    let builder = CreateInteractionResponseMessage::new()
        .content(format!("# :flag_ru: Вы успешно авторизовались!\n:black_small_square: Перенаправляем вас на сервер...\n# :flag_us: Verification is success\n:black_small_square: Moving you to server..."))
        .ephemeral(true);
    let response = CreateInteractionResponse::Message(builder);

    match component.create_response(&ctx.http, response).await {
        Ok(_) => {
            if let Some(member) = &component.member {
                if let Err(why) = member.add_roles(&ctx.http, &new_roles_id).await {
                    println!("buttons::verify_button::run add_role error => {why:?}");
                }

                if let Err(why) = member.remove_roles(&ctx.http, &delete_roles_id).await {
                    println!("buttons::verify_button::run add_role error => {why:?}");
                }
            }
        }
        Err(why) => {
            println!("buttons::verify_button::run create_response error => {why:?}");
        }
    }
    Ok(())
}

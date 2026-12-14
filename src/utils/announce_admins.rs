use serenity::all::{
    Context,
    ChannelId,
    RoleId,
    CreateMessage,
    Member
};

pub async fn run(ctx: &Context, member: &Member) -> Result<(), serenity::Error> {
    let channel_id: ChannelId = ChannelId::new(1576189546784231494);
    let role_announce: RoleId = RoleId::new(1574134879946543226);
    let builder = CreateMessage::new()
        .content(format!("# 🟩 Система уведомлений\n:black_small_square: Пользователь <@{}> присоединился на сервер, <@&{}>", member.user.id, role_announce));

    if let Err(why) = channel_id.send_message(&ctx.http, builder).await {
        println!("utils::announce_admins::run channel_say error => {why:?}");
    }
    Ok(())
}

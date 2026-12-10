use serenity::all::{
    Context,
    ChannelId,
    CreateMessage,
    Member
};

pub async fn run(ctx: &Context, member: &Member) -> Result<(), serenity::Error> {
    let channel_id: ChannelId = ChannelId::new(1576189546784231494);
    let builder = CreateMessage::new()
        .content(format!("# 🟩 Система уведомлений\n:black_small_square: Пользователь <@{}> присоединился на сервер", member.user.id));

    if let Err(why) = channel_id.send_message(&ctx.http, builder).await {
        println!("utils::announce_admins::run channel_say error => {why:?}");
    }
    Ok(())
}

use serenity::all::{
    Context,
    Message,
    RoleId,
    User,
    ChannelId
};

pub async fn run(ctx: &Context, message: &Message) -> Result<(), serenity::Error> {
    const BAN_CHANNELS: [ChannelId; 1] = [
        ChannelId::new(1580991195415322644)
    ];
    let channel_id: ChannelId = message.channel_id;
    let message_author: &User = &message.author;
    let unban_role: RoleId = RoleId::new(1580995925181079634);

    if message_author.bot || !BAN_CHANNELS.contains(&channel_id) {
        return Ok(());
    }
    if let Some(guild_id) = message.guild_id {
        if message.author.has_role(&ctx.http, guild_id, unban_role).await.unwrap_or(false) {
            return Ok(());
        }

        if let Err(why) = guild_id.ban_with_reason(&ctx.http, message_author, 7, "Spammer bot").await {
            println!("utils::is_spammer::run ban error => {why:?}");
        }
    }
    Ok(())
}

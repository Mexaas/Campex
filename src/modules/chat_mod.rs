use serenity::all::{Context, Message, EditMember, CreateMessage};

pub async fn run(ctx: &Context, message: &Message, content: &Vec<String>) -> Result<(), serenity::Error> {
    let Some(guild_id) = message.guild_id else {
        return Ok(());
    };
    let timestamp = (chrono::Utc::now() + chrono::Duration::minutes(1)).to_rfc3339();
    let edit = EditMember::new()
        .disable_communication_until(timestamp);

    if let Err(why) = guild_id.edit_member(&ctx.http, message.author.id, edit).await {
        println!("Backend modules::chat_mod::run edit_member error => {why:?}");
    }
    let builder = CreateMessage::new()
        .content(format!("# :flag_ru: Фильтрация чата\n:black_small_square: <@{}>, не ругайтесь в чате!\n:black_small_square: Заблокированное сообщение: ` {} `\n# :flag_us: Chat filter\n:black_small_square: <@{}>, do not use prohibited words here!\n:black_small_square: Blocked message: ` {} `", message.author.id, content.join(" "), message.author.id, content.join(" ")))
        .reference_message(message);
    let warn_message = message.channel_id.send_message(&ctx.http, builder).await?;

    let http = ctx.http.clone();
    let sent_channel_id = warn_message.channel_id;
    let sent_id = warn_message.id;
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(15)).await;
        if let Err(why) = sent_channel_id.delete_message(&http, sent_id).await {
            println!("Backend modules::chat_mod::run delete warning_message error => {why:?}");
        }
    });

    message.delete(&ctx.http).await?;

    Ok(())
}


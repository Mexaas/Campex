use serenity::all::{
    Context,
    Action,
    ChannelId,
    EditAutoModRule,
    AutomodEventType,
    GuildId,
    Trigger
};
use std::time::Duration;

pub async fn run(ctx: &Context, guild_id: GuildId) -> Result<(), serenity::Error> {
    let rule = EditAutoModRule::new()
        .name("Отсеиваем слабоумных")
        .event_type(AutomodEventType::MessageSend)
        .trigger(Trigger::Keyword{
            strings: vec![
                "discord.gg".to_string(),
                "discordapp.com/invite".to_string(),
                "discord.com/invite".to_string()
            ],
            regex_patterns: vec![
                r"(?i)d\s*[i1l]\s*[s5]\s*[cс]\s*[oо0]\s*r\s*d\s*(?:\.|dot|точка|com|ru)?\s*(?:gg|invite)".to_string(),
                r"(?i)(?:h\s*t\s*t\s*p\s*s?\s*:\s*/\s*/|w\s*w\s*w\s*\.)".to_string(),
                r"(?i)[a-z0-9-]{2,}\s*(?:\.|\[dot\]|\(dot\)|точка|тчк)\s*(?:gg|ru|com|net|org|xyz|me|io|tk|ly|cc|gl|to|su|site|online)\b".to_string(),
                r"(?i)(?:серв\w*|проект\w*|дискорд\w*|дс)\s+(?:в\s+(?:лс|личк\w*|био|профил\w*|обо\s+мне)|ссылк\w*\s+в)".to_string(),
                r"(?i)(?:\bв\s*п\b|взаимн\w*\s+пиар\w*|партнерк\w*|ищу\s+пиар)".to_string(),
                r"(?i)(?:бесплатн\w*|халяв\w*|раздач\w*|free)\s+(?:nitro|нитро|robux|робукс\w*|чит\w*|софт\w*|слив\w*)".to_string(),
            ],
            allow_list: vec![
                "*dsc.gg/campex*".to_string()
            ]
        })
        .actions(vec![
            Action::BlockMessage {
                custom_message: None
            },
            Action::Timeout(Duration::from_secs(3600)),
            Action::Alert(ChannelId::new(1576189546784231494))
        ]);
    if let Err(why) = guild_id.create_automod_rule(&ctx.http, rule).await {
        println!("modules::automod::run error => {why:?}")
    }

    Ok(())
}

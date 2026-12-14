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
            strings: vec![],
            regex_patterns: vec![
                r"(?i)d[\s\W_]*[i1l|][\s\W_]*[s5$][\s\W_]*[cс][\s\W_]*[oо0][\s\W_]*r[\s\W_]*d(?:[\s\W_]*a[\s\W_]*p[\s\W_]*p)?(?:[\s\W_]*(?:\.|dot|точка|тчк|com|ru|org)[\s\W_]*)*(?:g[\s\W_]*g|i[\s\W_]*n[\s\W_]*v[\s\W_]*i[\s\W_]*t[\s\W_]*e)".to_string(),
                r"(?i)(?:h[\s\W_]*t[\s\W_]*t[\s\W_]*p[\s\W_]*s?[\s\W_]*:[\s\W_]*\/[\s\W_]*\/|w[\s\W_]*w[\s\W_]*w[\s\W_]*\.)".to_string(),
                r"(?i)[a-z0-9-]{2,}\s*(?:\.|\[dot\]|\(dot\)|\[точка\]|\(точка\)|тчк)\s*(?:gg|ru|com|net|org|xyz|me|io|tk|ly|cc|gl|to|su|site|online|fun|club)\b".to_string(),
                r"(?i)(?:серв\w*|проект\w*|комьюнити|дискорд\w*|дс)\s+(?:.{0,25}\s+)?(?:в\s+(?:лс|личк\w*|директ\w*|био|профил\w*|статус\w*|обо\s+мне)|ссылк\w*\s+в)".to_string(),
                r"(?i)(?:\bв[\s\W_]*п\b|взаимн\w*\s+пиар\w*|партнерк\w*|ищу\s+пиар|пиар\s+менеджер\w*)".to_string(),
                r"(?i)(?:бесплатн\w*|халяв\w*|раздач\w*|free|get)\s+(?:.{0,20}\s+)?(?:nitro|нитро|robux|робукс\w*|vbucks|вбакс\w*|чит\w*|софт\w*|слив\w*)".to_string(),
            ],
            allow_list: vec![
                "https://dsc.gg/campex".to_string(),
                "dsc.gg/campex".to_string()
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

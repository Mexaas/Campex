use serenity::all::{Member, Context, RoleId, CreateMessage, ChannelId};
use std::time::Duration;
use std::collections::HashMap;

pub async fn run(ctx: &Context, member: &Member) -> Result<(), serenity::Error> {
    let newbie_roles_id: [RoleId; 2] = [
        RoleId::new(1576176219026624512),
        RoleId::new(1574134757997158540)
    ];

    if let Err(why) = member.add_roles(&ctx.http, &newbie_roles_id).await {
        println!("Backend modules::user_join.rs::run error => {why:?}");
    }
    let target_channels: HashMap<&str, Vec<ChannelId>> = HashMap::from([
        ("into_channels", vec![
         ChannelId::new(1579868221606072421),
         ChannelId::new(1579873666907250749),
         ChannelId::new(1574851548368871464)
        ]),

        ("announce_channels", vec![
         ChannelId::new(1576192019829755966)
        ])
    ]);

    let async_member = member.clone();
    let http = ctx.http.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(15)).await;

        let into_links = target_channels
            .get("into_channels")
            .map(|channels_id| {
                channels_id.iter()
                    .map(|id| format!("<#{}>", id)) 
                    .collect::<Vec<String>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let builder_format = format!(
            "# :flag_ru: <@{}>, привет! Удели :one: минутку\n:black_small_square: Очень рады тебя видеть на нашем сервере. На данный момент мы добавляем все больше и больше функционала, в будущем хотим разработать свою игру-экономику\n:black_small_square: А пока мы советуем тебе посетить каналы: {}. Форумы на разные темы, со своими правилами и бонусами. Регулярно мы отчитываемся перед нашими пользователями в канале разработок, что нового, что предстоит и в таком роде. Очень надеемся, что ты останешься у нас\n\n# :flag_us: <@{}>, hello! Give a :one: minute\n:black_small_square: Very glad to see you on our server. At the moment, we are adding more and more functionality, and in the future we want to develop our own game-economy\n:black_small_square: In the meantime, we advise you to visit the channels: {}. Forums on various topics, with their own rules and bonuses. We regularly report to our users in the development channel about what's new, what's upcoming, and so on. We really hope you stay with us",
            async_member.user.id,
            into_links,
            async_member.user.id,
            into_links
        );

        if let Some(announce_list) = target_channels.get("announce_channels") {
            for channel_id in announce_list {
                let builder = CreateMessage::new().content(&builder_format);

                match channel_id.send_message(&http, builder).await {
                    Ok(message) => {
                        tokio::time::sleep(Duration::from_secs(120)).await;

                        if let Err(why) = message.delete(&http).await {
                            println!("Backend modules::user_join::run delete_message error => {why:?}")
                        }
                    }
                    Err(why) => {
                        println!("Backend modules::user_join::run send_message error => {why:?}")
                    }
                }
            }
        }
    });
    Ok(())
}

use serenity::all::{Member, Context, RoleId, CreateMessage, ChannelId};
use std::time::Duration;
use std::collections::HashMap;

pub async fn run(ctx: &Context, member: &Member) -> Result<(), serenity::Error> {
    let role_id = RoleId::new(1576176120976506920);

    if let Err(why) = member.add_role(&ctx.http, role_id).await {
        println!("Backend modules::user_join.rs::run error => {why:?}");
    }
    let target_channels: HashMap<&str, Vec<ChannelId>> = HashMap::from([
        ("into_channels", vec![
         ChannelId::new(1573313813024088097),
         ChannelId::new(1574851548368871464)
        ]),

        ("announce_channels", vec![
         ChannelId::new(1576192019829755966)
        ])
    ]);

    let async_member = member.clone();
    let http = ctx.http.clone();
    let role_id_copy = role_id.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(20)).await;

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
            "# :bell: Оповещение\n<@{}>, не забудьте посетить каналы: {}",
            async_member.user.id,
            into_links
        );

        if let Some(announce_list) = target_channels.get("announce_channels") {
            for channel_id in announce_list {
                let builder = CreateMessage::new().content(&builder_format);

                if async_member.roles.contains(&role_id_copy) {
                    break;
                }
                match channel_id.send_message(&http, builder).await {
                    Ok(message) => {
                        tokio::time::sleep(Duration::from_secs(10)).await;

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

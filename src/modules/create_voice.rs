use serenity::all::{
    Context,
    VoiceState,
    ChannelId,
    PermissionOverwrite,
    PermissionOverwriteType,
    Permissions,
    CreateChannel,
    ChannelType
};

pub async fn run(ctx: &Context, new: &VoiceState, old: Option<&VoiceState>) -> Result<(), serenity::Error> {
    const NOT_TARGET_CHANNELS: [ChannelId; 2] = [
        ChannelId::new(1464615437898744046),
        ChannelId::new(1464627527103545417)
    ];
    const CREATE_CHANNEL_ID: u64 = 1464615437898744046;
    const CREATE_CHANNEL_CATEGORY_ID: u64 = 1464615368717766686;
    let create_channel_id = ChannelId::new(CREATE_CHANNEL_ID);
    let create_channel_category_id = ChannelId::new(CREATE_CHANNEL_CATEGORY_ID);

    if let Some(old_state) = old {
        if let Some(guild_id) = old_state.guild_id {
            let is_ignore = new.channel_id == old_state.channel_id;
            if is_ignore {
                return Ok(());
            }
            if let Some(old_channel_id) = old_state.channel_id {
                if NOT_TARGET_CHANNELS.contains(&old_channel_id) {
                    return Ok(());
                }
                let is_empty = {
                    if let Some(guild) = guild_id.to_guild_cached(&ctx.cache) {
                        !guild.voice_states.values().any(|v| v.channel_id == Some(old_channel_id) && v.user_id != old_state.user_id)
                    } else {
                        false
                    }
                };
                if is_empty {
                    if let Err(why) = old_channel_id.delete(&ctx.http).await {
                        println!("old_channel_id delete error => {why:?}");
                    }
                }
            }
        }
    }
    if let Some(guild_id) = new.guild_id {
        if let Some(new_channel_id) = new.channel_id {
            if new_channel_id == create_channel_id {
                if let Some(ref member) = new.member {
                    let permissions = vec![PermissionOverwrite {
                        allow: Permissions::MANAGE_CHANNELS,
                        deny: Permissions::empty(),
                        kind: PermissionOverwriteType::Member(new.user_id)
                    }];

                    let builder = CreateChannel::new("")
                        .name(format!("Канал {}", member.display_name()))
                        .kind(ChannelType::Voice)
                        .permissions(permissions)
                        .category(create_channel_category_id);

                    match guild_id.create_channel(&ctx.http, builder).await {
                        Ok(channel) => {
                            if let Err(why) = guild_id.move_member(&ctx.http, new.user_id, channel.id).await {
                                println!("guild_id.move_member error => {why:?}");
                            }
                        }
                        Err(why) => {
                            println!("guild_id.create_channel error => {why:?}");
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

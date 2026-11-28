use serenity::all::{Context, OnlineStatus, ActivityData};

pub fn run(ctx: &Context) {
    let activity = ActivityData::custom("🦀 listening server");
    ctx.set_presence(Some(activity), OnlineStatus::Online);
}

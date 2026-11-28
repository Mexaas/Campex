use serenity::model::application::CommandInteraction;
use serenity::all::{CreateInteractionResponse, CreateInteractionResponseMessage, RoleId};
use serenity::prelude::*;

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    let role_id = RoleId::new(1569039341466951911);
    let builder = CreateInteractionResponseMessage::new()
        .content(
format!(r#"
# :map: Помощь от <@&{}>
` /правила ` - выводит актуальные правила сервера
"#, role_id)
        )
        .ephemeral(true);
    let response = CreateInteractionResponse::Message(builder);

    command.create_response(&ctx.http, response).await
}

use serenity::all::{
    Context,
    ComponentInteraction
};
use crate::buttons;

pub struct ButtonRouter;

impl ButtonRouter {
    pub async fn handle(ctx: &Context, component: &ComponentInteraction) -> Result<(), serenity::Error> {
        match component.data.custom_id.as_str() {
            "VERIFY_BUTTON" => buttons::verify_button::run(&ctx, &component).await,
            _ => {
                Ok(())
            }
        }
    }
}

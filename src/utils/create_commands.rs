use serenity::all::{CreateCommand, Context, CreateCommandOption, CommandOptionType, Permissions, GuildId};

pub async fn run(ctx: &Context) {
    let guild_id: GuildId = GuildId::new(1573313813024088094);

    let slash_commands: Vec<CreateCommand> = vec![
        CreateCommand::new("создать_верификацию")
            .description("Создает роутер верификаций")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            ),

        CreateCommand::new("помощь")
            .description("Выводит все команды бота"),

        CreateCommand::new("правила")
            .description("Выводит актуальные правила"),

        CreateCommand::new("новый_текст")
            .description("Создание текста от имени бота")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::String, "new_text", "future text"
                )
                .name_localized("ru", "текст")
                .description_localized("ru", "Будущий отформатированный текст")
                .required(true)
            ),

        CreateCommand::new("бан")
            .description("Блокировка участника")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "ban target user"
                )
                .name_localized("ru", "пользователь")
                .description_localized("ru", "Пользователь, который будет заблокирован")
                .required(true)
            ),

        CreateCommand::new("разбан")
            .description("Разблокировка участника")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "unban target user"
                )
                .name_localized("ru", "пользователь")
                .description_localized("ru", "Пользователь, который будет разблокирован")
                .required(true)
            ),

        CreateCommand::new("мут")
            .description("Перевод участника в режим заглушки")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "mute target user"
                )
                .name_localized("ru", "пользователь")
                .description_localized("ru", "Пользователь, который будет заглушён")
                .required(true)
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::Integer, "duration", "mute duration"
                )
                .name_localized("ru", "минут")
                .description_localized("ru", "Длительность в минутах")
                .required(true)
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::String, "reason", "reason to mute"
                )
                .name_localized("ru", "причина")
                .description_localized("ru", "Причина, по которой произойдет заглушка")
                .required(false)
            ),
        CreateCommand::new("размут")
            .description("Убрать режим заглушки с участника")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "unmute target user"
                )
                .name_localized("ru", "пользователь")
                .description_localized("ru", "Пользователь, с которого будет снята заглушка")
                .required(true)
            )
    ];
    if let Err(why) = guild_id.set_commands(&ctx.http, slash_commands).await {
        println!("utils::create_commands register error => {why:?}");
    }
}

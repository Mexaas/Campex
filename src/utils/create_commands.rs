use serenity::all::{CreateCommand, Context, CreateCommandOption, CommandOptionType, Permissions, GuildId};

pub async fn run(ctx: &Context) {
    let guild_id: GuildId = GuildId::new(1573313813024088094);

    let slash_commands: Vec<CreateCommand> = vec![
        CreateCommand::new("automod_create")
            .name_localized("ru", "создать_автомод")
            .name_localized("en-US", "create_automod")
            .name_localized("en-GB", "create_automod")
            .description("create_automod_rules")
            .description_localized("ru", "Добавляет автомод на ваш сервер")
            .description_localized("en-US", "Add automod on your server")
            .description_localized("en-GB", "Add automod on your server")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            ),

        CreateCommand::new("create_verify_command")
            .name_localized("ru", "создать_верификацию")
            .name_localized("en-US", "create_verify")
            .name_localized("en-GB", "create_verify")
            .description("create_verify_description")
            .description_localized("ru", "Создает роутер верификаций")
            .description_localized("en-US", "Creates verification router")
            .description_localized("en-GB", "Creates verification router")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            ),

        CreateCommand::new("help_command")
            .name_localized("ru", "помощь")
            .name_localized("en-US", "help")
            .name_localized("en-GB", "help")
            .description("help_command_description")
            .description_localized("ru", "Выводит список доступных команд и справку")
            .description_localized("en-US", "Shows available commands and help")
            .description_localized("en-GB", "Shows available commands and help"),

        CreateCommand::new("rules_command")
            .name_localized("ru", "правила")
            .name_localized("en-US", "rules")
            .name_localized("en-GB", "rules")
            .description("rules_command_description")
            .description_localized("ru", "Выводит актуальные правила")
            .description_localized("en-US", "Shows the current server rules")
            .description_localized("en-GB", "Shows the current server rules"),

        CreateCommand::new("new_text_command")
            .name_localized("ru", "новый_текст")
            .name_localized("en-US", "new_text")
            .name_localized("en-GB", "new_text")
            .description("new_text_command_description")
            .description_localized("ru", "Создание текста от имени бота")
            .description_localized("en-US", "Creates a message on behalf of the bot")
            .description_localized("en-GB", "Creates a message on behalf of the bot")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::String, "new_text", "future text"
                )
                .name_localized("ru", "текст")
                .name_localized("en-US", "text")
                .name_localized("en-GB", "text")
                .description_localized("ru", "Будущий отформатированный текст")
                .description_localized("en-US", "Future formatted text")
                .description_localized("en-GB", "Future formatted text")
                .required(true)
            ),

        CreateCommand::new("ban_command")
            .name_localized("ru", "бан")
            .name_localized("en-US", "ban")
            .name_localized("en-GB", "ban")
            .description("ban_command_description")
            .description_localized("ru", "Блокировка участника")
            .description_localized("en-US", "Bans a member from the server")
            .description_localized("en-GB", "Bans a member from the server")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "ban target user"
                )
                .name_localized("ru", "пользователь")
                .name_localized("en-US", "user")
                .name_localized("en-GB", "user")
                .description_localized("ru", "Пользователь, который будет заблокирован")
                .description_localized("en-US", "User to be banned")
                .description_localized("en-GB", "User to be banned")
                .required(true)
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::String, "reason", "ban reason"
                )
                .name_localized("ru", "причина")
                .name_localized("en-US", "reason")
                .name_localized("en-GB", "reason")
                .description_localized("ru", "Причина блокировки")
                .description_localized("en-US", "Ban reason")
                .description_localized("en-GB", "Ban reason")
                .required(false)
            ),

        CreateCommand::new("unban_command")
            .name_localized("ru", "разбан")
            .name_localized("en-US", "unban")
            .name_localized("en-GB", "unban")
            .description("unban_command_description")
            .description_localized("ru", "Разблокировка участника")
            .description_localized("en-US", "Unbans a member")
            .description_localized("en-GB", "Unbans a member")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "unban target user"
                )
                .name_localized("ru", "пользователь")
                .name_localized("en-US", "user")
                .name_localized("en-GB", "user")
                .description_localized("ru", "Пользователь, который будет разблокирован")
                .description_localized("en-US", "User to be unbanned")
                .description_localized("en-GB", "User to be unbanned")
                .required(true)
            ),

        CreateCommand::new("mute_command")
            .name_localized("ru", "мут")
            .name_localized("en-US", "mute")
            .name_localized("en-GB", "mute")
            .description("mute_command_description")
            .description_localized("ru", "Перевод участника в режим заглушки")
            .description_localized("en-US", "Mutes a member")
            .description_localized("en-GB", "Mutes a member")
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "mute target user"
                )
                .name_localized("ru", "пользователь")
                .name_localized("en-US", "user")
                .name_localized("en-GB", "user")
                .description_localized("ru", "Пользователь, который будет заглушён")
                .description_localized("en-US", "User to be muted")
                .description_localized("en-GB", "User to be muted")
                .required(true)
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::Integer, "duration", "mute duration"
                )
                .name_localized("ru", "минут")
                .name_localized("en-US", "minutes")
                .name_localized("en-GB", "minutes")
                .description_localized("ru", "Длительность в минутах")
                .description_localized("en-US", "Duration in minutes")
                .description_localized("en-GB", "Duration in minutes")
                .required(true)
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::String, "reason", "reason to mute"
                )
                .name_localized("ru", "причина")
                .name_localized("en-US", "reason")
                .name_localized("en-GB", "reason")
                .description_localized("ru", "Причина, по которой произойдет заглушка")
                .description_localized("en-US", "Reason for the mute")
                .description_localized("en-GB", "Reason for the mute")
                .required(false)
            ),

        CreateCommand::new("unmute_command")
            .name_localized("ru", "размут")
            .name_localized("en-US", "unmute")
            .name_localized("en-GB", "unmute")
            .description("unmute_command_description")
            .description_localized("ru", "Убрать режим заглушки с участника")
            .description_localized("en-US", "Unmutes a member")
            .description_localized("en-GB", "Unmutes a member")
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "unmute target user"
                )
                .name_localized("ru", "пользователь")
                .name_localized("en-US", "user")
                .name_localized("en-GB", "user")
                .description_localized("ru", "Пользователь, с которого будет снята заглушка")
                .description_localized("en-US", "User to be unmuted")
                .description_localized("en-GB", "User to be unmuted")
                .required(true)
            )
    ];
    if let Err(why) = guild_id.set_commands(&ctx.http, slash_commands).await {
        println!("utils::create_commands register error => {why:?}");
    }
}

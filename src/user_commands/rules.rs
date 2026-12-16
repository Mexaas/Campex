use serenity::model::application::CommandInteraction;
use serenity::builder::{CreateInteractionResponse, CreateInteractionResponseMessage};
use serenity::prelude::*;

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    let rules_text: &str = match command.locale.as_str() {
        "ru" => {
r#"
# :flag_ru: Правила сервера
## :loud_sound: Текстовые и голосовые каналы
:black_small_square: Запрещены оскорбления, провокации, унижения, расизм, травля и нацизм. Имеет вес, когда пользователь не согласен на оскорбление
:black_small_square: Запрещается любой порнографический, эротический, вредоносный, рекламный и неприятный пользователям контент
:black_small_square: Запрещены многочисленные маты, [флуд](<https://ru.wikipedia.org/wiki/Флуд>), [капс](<https://ru.wikipedia.org/wiki/Caps_Lock>) и [спам](<https://ru.wikipedia.org/wiki/%D0%A1%D0%BF%D0%B0%D0%BC>), [оффтоп](<https://ru.wikipedia.org/wiki/%D0%A1%D0%B5%D1%82%D0%B5%D0%B2%D0%BE%D0%B9_%D1%8D%D1%82%D0%B8%D0%BA%D0%B5%D1%82#%D0%9E%D1%84%D1%84%D1%82%D0%BE%D0%BF>)
## :performing_arts: Аккаунты
:black_small_square: Запрещается создание аккаунтов/никнеймов, похожих на администрацию или пользователей сервера в плохих целях
:black_small_square: Запрещён доксинг, сваттинг и любое использование данных из профилей во вред другим
:black_small_square: Запрещается использовать любые уязвимости/баги на сервере, а также обходить наказания
## :mailbox_with_mail: Общие своды
:black_small_square: Администрация имеет полное право выбирать срок выдачи наказания
:black_small_square: Правила могут изменяться в любой момент, оповещение получают пользователи с режимом полных анонсов
"#
        },
        "en-US" | "en-GB" | _ => {
r#"
# :flag_us: Server Rules
## :loud_sound: Text and Voice Channels
:black_small_square: Insults, provocations, humiliation, racism, harassment, and Nazism are prohibited. It is particularly significant if a user does not consent to being insulted.
:black_small_square: Any content that is pornographic, erotic, malicious, promotional, or otherwise offensive/unpleasant to other users is prohibited.
:black_small_square: Excessive profanity, [flooding](<https://en.wikipedia.org/wiki/Flooding_(computer_networking)>), the use of [all-caps](<https://en.wikipedia.org/wiki/Caps_Lock>), [spamming](<https://en.wikipedia.org/wiki/Spam>), and [off-topic](<https://en.wikipedia.org/wiki/Off_topic>) discussion are prohibited
## :performing_arts: Accounts
:black_small_square: Creating accounts or usernames that impersonate the administration or other server users with malicious intent is prohibited.
:black_small_square: Doxing, swatting, and any use of profile information to cause harm to others are prohibited.
:black_small_square: Exploiting any vulnerabilities or bugs on the server, as well as circumventing punishments, is prohibited.
## :mailbox_with_mail: General Guidelines
:black_small_square: The administration reserves the full right to determine the duration of any punishment.
:black_small_square: Rules are subject to change at any time; users who have enabled full announcements will be notified of such changes
"#
        }
    };

    let builder = CreateInteractionResponseMessage::new()
        .content(format!("{}", rules_text))
        .ephemeral(true);
    let response = CreateInteractionResponse::Message(builder);

    command.create_response(&ctx.http, response).await
}

//! The texts of the messages of the mod, in English, Russian and Ukrainian (the `messages!` table).

use super::Lang;

macro_rules! messages {
    ($($key:ident: $en:literal, $ru:literal, $uk:literal;)*) => {
        /// A message of the mod.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Key { $($key,)* }

        impl Key {
            pub const ALL: &[Key] = &[$(Key::$key,)*];

            /// The text of the message in `lang`, with its places.
            pub fn text(self, lang: Lang) -> &'static str {
                match (self, lang) {
                    $(
                        (Key::$key, Lang::En) => $en,
                        (Key::$key, Lang::Ru) => $ru,
                        (Key::$key, Lang::Uk) => $uk,
                    )*
                }
            }
        }
    };
}

messages! {
    NotTrusted:
        "This land is claimed by {owner}. They have not trusted you here.",
        "Эта земля — приват игрока {owner}. Он не дал вам здесь доступа.",
        "Ця земля — приват гравця {owner}. Він не дав вам тут доступу.";
    NotYourBody:
        "This body is not yours. This land is claimed by {owner}.",
        "Это не ваше тело. Эта земля — приват игрока {owner}.",
        "Це не ваше тіло. Ця земля — приват гравця {owner}.";
    OwnedBy:
        "This land is claimed by {owner}.",
        "Эта земля — приват игрока {owner}.",
        "Ця земля — приват гравця {owner}.";
    NotClaimed:
        "This land is not claimed.",
        "Эта земля никому не принадлежит.",
        "Ця земля нікому не належить.";
    Overlaps:
        "This claim overlaps the claim of {owner}.",
        "Этот приват заходит на приват игрока {owner}.",
        "Цей приват заходить на приват гравця {owner}.";
    TooSmall:
        "A claim must be at least {width} blocks wide and {area} blocks in area.",
        "Приват должен быть не уже {width} блоков и не меньше {area} блоков по площади.",
        "Приват має бути не вужчим за {width} блоків і не меншим за {area} блоків за площею.";
    NotEnoughBlocks:
        "This claim needs {needed} claim blocks. You have {left}.",
        "Этому привату нужно {needed} блоков привата. У вас есть {left}.",
        "Цьому привату потрібно {needed} блоків привату. У вас є {left}.";
    Claimed:
        "Claim made: {area} blocks. Claim blocks left: {left}.",
        "Приват создан: {area} блоков. Осталось блоков привата: {left}.",
        "Приват створено: {area} блоків. Залишилось блоків привату: {left}.";
    Resized:
        "Claim changed: {area} blocks. Claim blocks left: {left}.",
        "Приват изменён: {area} блоков. Осталось блоков привата: {left}.",
        "Приват змінено: {area} блоків. Залишилось блоків привату: {left}.";
    FirstCorner:
        "First corner marked. Now right-click the opposite corner with the golden shovel.",
        "Первый угол отмечен. Теперь нажмите золотой лопатой на противоположный угол.",
        "Перший кут позначено. Тепер натисніть золотою лопатою на протилежний кут.";
    ResizeStart:
        "Right-click the new place of this corner with the golden shovel.",
        "Нажмите золотой лопатой на новое место этого угла.",
        "Натисніть золотою лопатою на нове місце цього кута.";
    NotInClaim:
        "You are not in a claim.",
        "Вы не в привате.",
        "Ви не в приваті.";
    OnlyOwnerRemoves:
        "Only the owner of this claim can remove it.",
        "Удалить этот приват может только его владелец.",
        "Видалити цей приват може лише його власник.";
    Abandoned:
        "Claim removed. Claim blocks left: {left}.",
        "Приват удалён. Осталось блоков привата: {left}.",
        "Приват видалено. Залишилось блоків привату: {left}.";
    ConfirmAbandonAll:
        "This removes all your claims ({count}). Run the command again within 30 seconds to confirm.",
        "Это удалит все ваши приваты ({count}). Повторите команду в течение 30 секунд, чтобы подтвердить.",
        "Це видалить усі ваші привати ({count}). Повторіть команду протягом 30 секунд, щоб підтвердити.";
    AbandonedAll:
        "All your claims are removed ({count}). Claim blocks left: {left}.",
        "Все ваши приваты удалены ({count}). Осталось блоков привата: {left}.",
        "Усі ваші привати видалено ({count}). Залишилось блоків привату: {left}.";
    NoClaims:
        "You have no claims.",
        "У вас нет приватов.",
        "У вас немає приватів.";
    UnknownPlayer:
        "No player with the name {name} has been on this server.",
        "Игрок с ником {name} ещё не заходил на этот сервер.",
        "Гравець з ніком {name} ще не заходив на цей сервер.";
    NeedManager:
        "You need manager trust in this claim to do this.",
        "Для этого нужен доступ управляющего в этом привате.",
        "Для цього потрібен доступ керівника в цьому приваті.";
    OnlyOwnerManager:
        "Only the owner of the claim can give manager trust.",
        "Доступ управляющего может дать только владелец привата.",
        "Доступ керівника може дати лише власник привату.";
    Trusted:
        "{name}: {level}. Claims changed: {count}.",
        "{name}: {level}. Изменено приватов: {count}.",
        "{name}: {level}. Змінено приватів: {count}.";
    Untrusted:
        "{name}: no trust. Claims changed: {count}.",
        "{name}: доступ убран. Изменено приватов: {count}.",
        "{name}: доступ прибрано. Змінено приватів: {count}.";
    TrustAccess:
        "access (doors, buttons, beds)",
        "доступ к дверям, кнопкам и кроватям",
        "доступ до дверей, кнопок і ліжок";
    TrustContainer:
        "containers and animals",
        "доступ к сундукам и животным",
        "доступ до скринь і тварин";
    TrustBuild:
        "building",
        "право строить",
        "право будувати";
    TrustManager:
        "manager (can trust others)",
        "управляющий (может давать доступ)",
        "керівник (може давати доступ)";
    TrustListHead:
        "Claim of {owner}:",
        "Приват игрока {owner}:",
        "Приват гравця {owner}:";
    TrustListLine:
        "{level}: {names}",
        "{level}: {names}",
        "{level}: {names}";
    TrustListEmpty:
        "Nobody is trusted here.",
        "Здесь ни у кого нет доступа.",
        "Тут ні в кого немає доступу.";
    BlocksOnline:
        "Claim blocks of {name}: {earned} (bonus {bonus}), used {used}, left {left}.",
        "Блоки привата {name}: {earned} (бонус {bonus}), занято {used}, осталось {left}.",
        "Блоки привату {name}: {earned} (бонус {bonus}), зайнято {used}, залишилось {left}.";
    BlocksOffline:
        "Claim blocks of {name}: bonus {bonus}, used {used}. The player is not online.",
        "Блоки привата {name}: бонус {bonus}, занято {used}. Игрок не в сети.",
        "Блоки привату {name}: бонус {bonus}, зайнято {used}. Гравець не в мережі.";
    ClaimLine:
        "{dimension} {x1} {z1} to {x2} {z2}: {area} blocks",
        "{dimension} от {x1} {z1} до {x2} {z2}: {area} блоков",
        "{dimension} від {x1} {z1} до {x2} {z2}: {area} блоків";
    BonusSet:
        "{name} now has {bonus} bonus claim blocks.",
        "У {name} теперь {bonus} бонусных блоков привата.",
        "У {name} тепер {bonus} бонусних блоків привату.";
    PlayersOnly:
        "Only a player can run this command.",
        "Эту команду может выполнить только игрок.",
        "Цю команду може виконати лише гравець.";
    ConfirmButton:
        "[confirm]",
        "[подтвердить]",
        "[підтвердити]";
    ConfirmHover:
        "Click to remove all your claims",
        "Нажмите, чтобы удалить все ваши приваты",
        "Натисніть, щоб видалити всі ваші привати";
    ServerLand:
        "This land belongs to the server. You cannot do this here.",
        "Эта земля принадлежит серверу. Здесь этого делать нельзя.",
        "Ця земля належить серверу. Тут цього робити не можна.";
    OwnedByServer:
        "This land belongs to the server.",
        "Эта земля принадлежит серверу.",
        "Ця земля належить серверу.";
    OverlapsServer:
        "This claim overlaps land of the server.",
        "Этот приват заходит на землю сервера.",
        "Цей приват заходить на землю сервера.";
    TrustListServer:
        "Admin claim:",
        "Приват сервера:",
        "Приват сервера:";
    AdminClaimMade:
        "Admin claim {id} made in {dimension}: {x1} {z1} to {x2} {z2}, {area} blocks.",
        "Приват сервера {id} создан в {dimension}: от {x1} {z1} до {x2} {z2}, {area} блоков.",
        "Приват сервера {id} створено в {dimension}: від {x1} {z1} до {x2} {z2}, {area} блоків.";
    AdminClaimThere:
        "Admin claim {id} is there already.",
        "Приват сервера {id} уже есть.",
        "Приват сервера {id} вже є.";
    AdminClaimOverlaps:
        "Not made: it overlaps claim {id} of {owner} ({x1} {z1} to {x2} {z2}).",
        "Не создан: заходит на приват {id} игрока {owner} (от {x1} {z1} до {x2} {z2}).",
        "Не створено: заходить на приват {id} гравця {owner} (від {x1} {z1} до {x2} {z2}).";
    AdminClaimLine:
        "{id}: {dimension} {x1} {z1} to {x2} {z2}, {area} blocks",
        "{id}: {dimension} от {x1} {z1} до {x2} {z2}, {area} блоков",
        "{id}: {dimension} від {x1} {z1} до {x2} {z2}, {area} блоків";
    AdminClaimNone:
        "There are no admin claims.",
        "Приватов сервера нет.",
        "Приватів сервера немає.";
    AdminResized:
        "Admin claim changed: {area} blocks.",
        "Приват сервера изменён: {area} блоков.",
        "Приват сервера змінено: {area} блоків.";
    AdminRemoved:
        "Admin claim removed.",
        "Приват сервера удалён.",
        "Приват сервера видалено.";
}

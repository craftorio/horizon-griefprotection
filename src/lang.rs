//! The messages of the mod, in English, Russian and Ukrainian. The server sends each player the text in the
//! language of their game (English for other languages), so players do not need the mod on their client.
//!
//! A text can have places for values: `{owner}` takes the value named `owner`.

/// A language of the messages.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Lang {
    #[default]
    En,
    Ru,
    Uk,
}

impl Lang {
    /// The language of a game language code (`uk_ua`, `ru_ru`, `en_us`...).
    pub fn of(code: &str) -> Lang {
        let code = code.to_ascii_lowercase();
        if code.starts_with("uk") {
            Lang::Uk
        } else if code.starts_with("ru") {
            Lang::Ru
        } else {
            Lang::En
        }
    }
}

mod messages;
pub use messages::Key;

/// What a message is: it gives the colours of the message in chat, as GriefDefender has them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// Something is refused: red, the values gold.
    Refusal,
    /// Something is done: green, the values yellow.
    Done,
    /// Information: aqua, the values white.
    Info,
}

impl Kind {
    /// The colour of the text, and of the values in it.
    pub fn colors(self) -> (&'static str, &'static str) {
        match self {
            Kind::Refusal => ("red", "gold"),
            Kind::Done => ("green", "yellow"),
            Kind::Info => ("aqua", "white"),
        }
    }
}

impl Key {
    pub fn kind(self) -> Kind {
        use Key::*;
        match self {
            NotTrusted | NotYourBody | Overlaps | TooSmall | NotEnoughBlocks | NotInClaim | OnlyOwnerRemoves
            | NoClaims | UnknownPlayer | NeedManager | OnlyOwnerManager | PlayersOnly | ConfirmAbandonAll
            | ServerLand | OverlapsServer | AdminClaimOverlaps => Kind::Refusal,
            Claimed | Resized | Abandoned | AbandonedAll | Trusted | Untrusted | BonusSet | AdminClaimMade
            | AdminResized | AdminRemoved => Kind::Done,
            _ => Kind::Info,
        }
    }
}

/// A part of a message: plain text, or a value put in a place.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Piece {
    pub text: String,
    pub value: bool,
}

/// The text of `key` in `lang` in parts: the text between the places, and the value of each place.
pub fn pieces(lang: Lang, key: Key, values: &[(&str, &dyn std::fmt::Display)]) -> Vec<Piece> {
    let mut parts = Vec::new();
    let mut rest = key.text(lang);
    while let Some(start) = rest.find('{') {
        let Some(end) = rest[start..].find('}').map(|e| start + e) else {
            break;
        };
        let name = &rest[start + 1..end];
        match values.iter().find(|(n, _)| *n == name) {
            Some((_, value)) => {
                if start > 0 {
                    parts.push(Piece {
                        text: rest[..start].to_owned(),
                        value: false,
                    });
                }
                parts.push(Piece {
                    text: value.to_string(),
                    value: true,
                });
            }
            None => parts.push(Piece {
                text: rest[..=end].to_owned(),
                value: false,
            }),
        }
        rest = &rest[end + 1..];
    }
    if !rest.is_empty() {
        parts.push(Piece {
            text: rest.to_owned(),
            value: false,
        });
    }
    parts
}

fn colored(text: impl Into<String>, color: &str) -> mod_api::Text {
    let mut style = mod_api::text::TextStyle::default();
    style.color = Some(color.to_owned());
    mod_api::Text::literal(text).with_style(style)
}

/// The message `key` in `lang` for chat or the action bar: coloured by its kind, the values in their own colour.
pub fn styled(lang: Lang, key: Key, values: &[(&str, &dyn std::fmt::Display)]) -> mod_api::Text {
    let (text, value) = key.kind().colors();
    pieces(lang, key, values)
        .into_iter()
        .fold(colored("", text), |line, piece| {
            line.append(colored(piece.text, if piece.value { value } else { text }))
        })
}

/// A button in chat: `label` in green, `hover` shown on it, and `command` run on a click.
pub fn button(lang: Lang, label: Key, hover: Key, command: &str) -> mod_api::Text {
    let mut style = mod_api::text::TextStyle::default();
    style.color = Some("green".to_owned());
    style.bold = Some(true);
    style.click = Some(mod_api::text::TextClick::RunCommand(command.to_owned()));
    style.hover = Some(mod_api::TextHover::Text(Box::new(colored(hover.text(lang), "gray"))));
    mod_api::Text::literal(label.text(lang)).with_style(style)
}

/// The text of `key` in `lang`, with each `{name}` place set from `values`.
pub fn say(lang: Lang, key: Key, values: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut text = key.text(lang).to_owned();
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), &value.to_string());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_message_has_three_texts_with_the_same_places() {
        let places = |text: &str| {
            let mut found: Vec<String> = text
                .split('{')
                .skip(1)
                .filter_map(|part| part.split_once('}').map(|(name, _)| name.to_owned()))
                .collect();
            found.sort();
            found
        };
        for key in Key::ALL {
            let en = places(key.text(Lang::En));
            for lang in [Lang::Ru, Lang::Uk] {
                assert!(!key.text(lang).is_empty(), "{key:?} {lang:?}");
                assert_eq!(places(key.text(lang)), en, "{key:?} {lang:?}");
            }
        }
    }

    #[test]
    fn a_message_is_split_into_text_and_values() {
        let parts = pieces(Lang::En, Key::NotEnoughBlocks, &[("needed", &100), ("left", &40)]);
        let text: Vec<(&str, bool)> = parts.iter().map(|p| (p.text.as_str(), p.value)).collect();
        assert_eq!(
            text,
            vec![
                ("This claim needs ", false),
                ("100", true),
                (" claim blocks. You have ", false),
                ("40", true),
                (".", false)
            ]
        );
        let plain: String = pieces(Lang::Ru, Key::OwnedBy, &[("owner", &"Alex")])
            .into_iter()
            .map(|p| p.text)
            .collect();
        assert_eq!(plain, say(Lang::Ru, Key::OwnedBy, &[("owner", &"Alex")]));
        assert_eq!(Key::NotTrusted.kind(), Kind::Refusal);
        assert_eq!(Key::Claimed.kind(), Kind::Done);
        assert_eq!(Key::FirstCorner.kind(), Kind::Info);
    }

    #[test]
    fn the_language_comes_from_the_game_language_code() {
        assert_eq!(Lang::of("uk_ua"), Lang::Uk);
        assert_eq!(Lang::of("ru_RU"), Lang::Ru);
        assert_eq!(Lang::of("de_de"), Lang::En);
        assert_eq!(
            say(Lang::Uk, Key::OwnedBy, &[("owner", &"Alex")]),
            "Ця земля — приват гравця Alex."
        );
    }
}

//! The language of the interface. `player` writes it in the settings file and
//! `usbdisk` reads it. Each application has its own texts, in `texts.rs`.

/// On the card, outside the MIDI folder that a computer sees.
pub const SETTINGS_FILE: &str = "/var/lib/player/settings";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    English,
    French,
    German,
    Dutch,
    Spanish,
    Italian,
}

impl Lang {
    pub const ALL: [Lang; 6] = [
        Lang::English,
        Lang::French,
        Lang::German,
        Lang::Dutch,
        Lang::Spanish,
        Lang::Italian,
    ];

    /// As written in the settings file.
    pub fn code(self) -> &'static str {
        match self {
            Lang::English => "en",
            Lang::French => "fr",
            Lang::German => "de",
            Lang::Dutch => "nl",
            Lang::Spanish => "es",
            Lang::Italian => "it",
        }
    }

    /// In the language itself, so that its readers find it.
    pub fn name(self) -> &'static str {
        match self {
            Lang::English => "English",
            Lang::French => "Français",
            Lang::German => "Deutsch",
            Lang::Dutch => "Nederlands",
            Lang::Spanish => "Español",
            Lang::Italian => "Italiano",
        }
    }

    pub fn next(self) -> Self {
        self.step(1)
    }

    pub fn previous(self) -> Self {
        self.step(Self::ALL.len() - 1)
    }

    fn step(self, by: usize) -> Self {
        Self::ALL[(self as usize + by) % Self::ALL.len()]
    }

    /// English if the settings have no language, or one we do not know.
    pub fn from_settings(text: &str) -> Self {
        let code = setting(text, "language");
        Self::ALL
            .into_iter()
            .find(|lang| Some(lang.code()) == code)
            .unwrap_or_default()
    }
}

/// The value of `name` in the settings, written `name=value`, one per line.
pub fn setting<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == name)
        .map(|(_, value)| value.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_read_back() {
        for lang in Lang::ALL {
            let text = format!("auto_off=on\nlanguage={}\n", lang.code());
            assert_eq!(Lang::from_settings(&text), lang);
        }
    }

    #[test]
    fn an_unknown_language_is_english() {
        for text in ["", "language=", "language=xx", "damaged"] {
            assert_eq!(Lang::from_settings(text), Lang::English);
        }
    }

    #[test]
    fn the_choice_goes_around() {
        let mut lang = Lang::English;
        for _ in Lang::ALL {
            assert_eq!(lang.next().previous(), lang);
            lang = lang.next();
        }
        assert_eq!(lang, Lang::English);
        assert_eq!(lang.previous(), Lang::Italian);
    }
}

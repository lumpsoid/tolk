use std::fmt;

use serde::{Deserialize, Serialize};

/// A language code, two or three lower-case ASCII letters (`en`, `ru`, `sh`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Language(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("not a language code: {0:?}")]
pub struct InvalidLanguage(pub String);

impl Language {
    pub fn parse(code: &str) -> Result<Language, InvalidLanguage> {
        let valid = (2..=3).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_lowercase());
        if valid {
            Ok(Language(code.to_owned()))
        } else {
            Err(InvalidLanguage(code.to_owned()))
        }
    }

    pub fn code(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Language {
    type Error = InvalidLanguage;

    fn try_from(code: String) -> Result<Language, InvalidLanguage> {
        Language::parse(&code)
    }
}

impl From<Language> for String {
    fn from(language: Language) -> String {
        language.0
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Language;

    #[test]
    fn takes_two_or_three_lower_case_letters() {
        for code in ["en", "ru", "sh", "srp"] {
            assert_eq!(
                Language::parse(code).map(|l| l.code().to_owned()),
                Ok(code.to_owned())
            );
        }
    }

    #[test]
    fn refuses_anything_else() {
        for code in ["", "e", "EN", "en-US", "engl", "р у"] {
            assert!(Language::parse(code).is_err(), "{code:?}");
        }
    }
}

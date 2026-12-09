//! Search keys: text folded so that what a user types finds what a dictionary writes.
//!
//! Every language: lower case, no diacritics (stress marks, tone marks, `ё` -> `е`, `é` -> `e`,
//! and `й` -> `и` with them: a few extra candidates for the ranking to order, never a miss),
//! whitespace collapsed. Serbo-Croatian is also written in both scripts, so its keys are in Latin
//! whatever the text's script: `кућа` and `kuća` share the key `kuca`.

use tolk_pack::Language;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// The key of `text`, a headword, a form or a query, in `language`.
pub fn key(text: &str, language: &Language) -> String {
    let latin_only = is_serbo_croatian(language);
    let mut key = String::with_capacity(text.len());
    let mut space_pending = false;
    for c in text.nfd().flat_map(char::to_lowercase) {
        if is_combining_mark(c) {
            continue;
        }
        if c.is_whitespace() {
            space_pending = !key.is_empty();
            continue;
        }
        if space_pending {
            key.push(' ');
            space_pending = false;
        }
        let folded = if latin_only {
            serbian_cyrillic_to_latin(c)
        } else {
            None
        };
        match folded.or_else(|| fold_letter(c)) {
            Some(letters) => key.push_str(letters),
            None => key.push(c),
        }
    }
    key
}

/// Serbo-Croatian and the standard languages written as it.
fn is_serbo_croatian(language: &Language) -> bool {
    matches!(language.code(), "sh" | "sr" | "hr" | "bs")
}

/// A Serbian Cyrillic letter in Latin, already folded (`ч` -> `c`, as `č` folds to `c`).
fn serbian_cyrillic_to_latin(c: char) -> Option<&'static str> {
    Some(match c {
        'а' => "a",
        'б' => "b",
        'в' => "v",
        'г' => "g",
        'д' => "d",
        'ђ' => "d",
        'е' => "e",
        'ж' => "z",
        'з' => "z",
        'и' => "i",
        'ј' => "j",
        'к' => "k",
        'л' => "l",
        'љ' => "lj",
        'м' => "m",
        'н' => "n",
        'њ' => "nj",
        'о' => "o",
        'п' => "p",
        'р' => "r",
        'с' => "s",
        'т' => "t",
        'ћ' => "c",
        'у' => "u",
        'ф' => "f",
        'х' => "h",
        'ц' => "c",
        'ч' => "c",
        'џ' => "dz",
        'ш' => "s",
        _ => return None,
    })
}

/// Letters whose diacritic is part of the letter, so decomposing leaves it on.
fn fold_letter(c: char) -> Option<&'static str> {
    Some(match c {
        'đ' => "d",
        'ł' => "l",
        'ø' => "o",
        'æ' => "ae",
        'œ' => "oe",
        'ß' => "ss",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::key;
    use tolk_pack::Language;

    fn check(language: &str, cases: &[(&str, &str)]) {
        let language = Language::parse(language).unwrap();
        for (text, expected) in cases {
            assert_eq!(key(text, &language), *expected, "{language}: {text:?}");
        }
    }

    #[test]
    fn english_folds_case_diacritics_and_whitespace() {
        check(
            "en",
            &[
                ("Dog", "dog"),
                ("café", "cafe"),
                ("naïve", "naive"),
                ("encyclopædia", "encyclopaedia"),
                ("  hot   dog ", "hot dog"),
                ("e-mail", "e-mail"),
            ],
        );
    }

    #[test]
    fn russian_drops_stress_and_ё() {
        check(
            "ru",
            &[
                ("соба́ка", "собака"),
                ("Соба́ка", "собака"),
                ("собака", "собака"),
                ("ёж", "еж"),
                ("Ёлка", "елка"),
                ("мой", "мои"),
                ("пёс", "пес"),
            ],
        );
    }

    #[test]
    fn russian_stays_in_cyrillic() {
        check("ru", &[("щука", "щука"), ("объём", "объем")]);
    }

    #[test]
    fn serbian_cyrillic_and_latin_share_a_key() {
        for (cyrillic, latin, expected) in [
            ("кућа", "kuća", "kuca"),
            ("љубав", "ljubav", "ljubav"),
            ("њега", "njega", "njega"),
            ("џеп", "džep", "dzep"),
            ("ђак", "đak", "dak"),
            ("чаша", "čaša", "casa"),
            ("жаба", "žaba", "zaba"),
            ("Шума", "Šuma", "suma"),
        ] {
            check("sh", &[(cyrillic, expected), (latin, expected)]);
        }
    }

    #[test]
    fn serbian_drops_tone_marks() {
        check(
            "sh",
            &[("àbdest", "abdest"), ("а̀бдест", "abdest"), ("tȋ", "ti")],
        );
    }

    #[test]
    fn every_serbo_croatian_code_is_latin_only() {
        for code in ["sh", "sr", "hr", "bs"] {
            check(code, &[("кућа", "kuca")]);
        }
    }
}

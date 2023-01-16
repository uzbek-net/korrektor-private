use regex::Regex;
use fancy_regex::Regex as Fancy_re;
use ispell::{IspellError, SpellLauncher};
use crate::utils;

const CORRECT: [(&str, &str); 9] = [
    ("ʻ|ʼ|'|‘|’|‛|′|ʽ|`", "ʼ"),
    ("G[ʻʼ'‘’‛′ʽ`]", "G‘"),
    ("g[ʻʼ'‘’‛′ʽ`]", "g‘"),
    ("O[ʻʼ'‘’‛′ʽ`]", "O‘"),
    ("o[ʻʼ'‘’‛′ʽ`]", "o‘"),
    ("([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])Яна-да([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])", "$1Янада$2"),
    ("([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])яна-да([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])", "$1янада$2"),
    ("(\\d+)\\s+(yanvar|fevral|mart|aprel|may|iyun|iyul|avgust|sentyabr|oktyabr|noyabr|dekabr|YANVAR|FEVRAL|MART|APREL|MAY|IYUN|IYUL|AVGUST|SENTYABR|OKTYABR|NOYABR|DEKABR)", "$1-$2"),
    ("(\\d{3,4})\\s+(yil|YIL|y\\.)", "$1-$2"),
];


pub fn remove_modifiers(text: &str) -> String {
    let mut input = text.to_string();

    let mut re = Regex::new(r"\b[A-Z]+[a-z]+[A-Z]+[a-z]*(\b)|(\b)[A-Z]{2,}[a-z]*\b").unwrap();
    input = re.replace_all(&input, "").as_ref().to_string();

    re = Regex::new(r"([aouei]g|[aouei]g‘)\-(a|u)\b").unwrap();
    input = re.replace_all(&input, "$1г$2").as_ref().to_string();

    re = Regex::new(r"\-(a|ku|yu|u|da|ya|chi)\b").unwrap();
    input = re.replace_all(&input, "").as_ref().to_string();

    re = Regex::new(r"\-").unwrap();
    input = re.replace_all(&input, " ").as_ref().to_string();

    re = Regex::new(r"([^a-zA-Z\-‘’])\b").unwrap();
    input = re.replace_all(&input, "$1").as_ref().to_string();

    input
}

pub fn correct(text: &str) -> String {
    let mut input: String = text.to_string();

    for (pattern, replacement) in CORRECT.into_iter() {
        let re = Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    };

    let re = Regex::new(r"(\d+)-(январ|феврал|март|апрел|май|июн|июл|август|сентябр|октябр|ноябр|декабр|ЯНВАР|ФЕВРАЛ|МАРТ|АПРЕЛ|МАЙ|ИЮН|ИЮЛ|АВГУСТ|СЕНТЯБР|ОКТЯБР|НОЯБР|ДЕКАБР)").unwrap();
    input = re.replace_all(&input, "$1 $2").as_ref().to_string();
    let re = Regex::new(r"(\d+)-(йил|ЙИЛ|й\.)").unwrap();
    input = re.replace_all(&input, "$1 $2").as_ref().to_string();
    let re = Regex::new(r"\bnuqtai nazar").unwrap();
    input = re.replace_all(&input, "nuqtayi nazar").as_ref().to_string();
    let re = Regex::new(r"\btarjimai hol").unwrap();
    input = re.replace_all(&input, "tarjimayi hol").as_ref().to_string();

    input
}

// TODO: @katsuki-yuri Implement #[derive(Serialize, Deserialize)] for IspellError

pub fn get_correction_suggestions(text: &str, lang: &str) -> Vec<IspellError> {
    // wrap url, mail addresses, and usernames
    let input: String = utils::get_wrapped_text(text);

    check_wrapped_text(&input, lang)
}

fn check_wrapped_text(text: &str, lang: &str) -> Vec<IspellError> {
    let mut corrections: Vec<IspellError> = vec![];

    let re = Fancy_re::new("([^〈〉](?![^〈]*〉))+").unwrap();
    for capture in re.captures_iter(text) {
        let capture = &capture.unwrap()[0].to_string();

        // add spell checker result to corrections
        let correction = check_spelling(capture, lang);
        corrections.extend(correction);
    }

    corrections
}

fn check_spelling(text: &str, lang: &str) -> Vec<IspellError> {
    let language = match lang {
        "cyr" => "uz-cyr".to_string(),
        "lat" => "uz-lat".to_string(),
        _ => "uz-lat".to_string(),
    };

    let mut checker = match SpellLauncher::new().hunspell().dictionary(language).launch() {
        Ok(checker) => checker,
        Err(_) => panic!("Checker for spelling creation failed!")
    };

    match checker.check(text) {
        Ok(errors) => errors,
        Err(_) => panic!("Error checking by spell checker failed!")
    }
}

#[cfg(test)]
mod as_tests {
    use super::*;

    #[test]
    fn remove_modifiers_test() {
        assert_eq!(remove_modifiers("stul- stul-ku"), String::from("stul  stul"));
    }

    #[test]
    fn correct_test() {
        assert_eq!(correct("2022-йил 12 yanvar"), String::from("2022 йил 12-yanvar"));
    }

    #[test]
    fn check_latin_test() {
        let errors_lat: Vec<IspellError> =
            vec![IspellError {
                misspelled: "chroyli".to_string(),
                position: 0,
                suggestions: vec![
                    "choyli".to_string(),
                    "chiroyli".to_string(),
                    "chorpoyli".to_string(),
                    "choroynali".to_string(),
                    "choykorli".to_string(),
                    "chiroyi".to_string(),
                    "zichroqli".to_string()]
            }];
        let errors_cyr: Vec<IspellError> =
            vec![IspellError {
                misspelled: "чройли".to_string(),
                position: 0,
                suggestions: vec![
                    "чойли".to_string(),
                    "чиройли".to_string(),
                    "чорпойли".to_string(),
                    "ойлили".to_string(),
                    "ойликчи".to_string(),
                    "чоройнали".to_string(),
                    "бройлерли".to_string()]
            }];

        assert_eq!(check_spelling("chroyli", "lat"), errors_lat);
        assert_eq!(check_spelling("chroyli", ""), errors_lat);
        assert_eq!(check_spelling("чройли", "cyr"), errors_cyr);
    }

    #[test]
    fn check_wrapped_text_test() {
        assert_eq!(check_wrapped_text("〈@hello〉 〈〈nyan@mail.uz〉〉 〈〈nya@mail.uz〉〉 〈https://nyan.com〉 go'zal 〈@crystalny〉", "lat"), vec![]);
    }

    #[test]
    fn get_suggestions_test() {
        assert_eq!(get_correction_suggestions("@hello nyan@mail.uz nya@mail.uz https://nyan.com go'zal @crystalny", "lat"), vec![]);
    }
}
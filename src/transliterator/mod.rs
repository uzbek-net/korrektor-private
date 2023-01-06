pub(crate) mod constants;

use fancy_regex::Regex as Fancy_re;
use inflector::Inflector;

use crate::utils;

pub const TO_CYR: [(&str, &str); 19] = [
    ("G[ʻʼ'‘’‛′ʽ`]", "Ғ"),
    ("g[ʻʼ'‘’‛′ʽ`]", "ғ"),
    ("O[ʻʼ'‘’‛′ʽ`]", "Ў"),
    ("o[ʻʼ'‘’‛′ʽ`]", "ў"),
    ("ʻ|ʼ|'|‘|’|‛|′|ʽ|`", "ʼ"),
    ("\\bMЎJ", "МЎЪЖ"),
    ("\\bMўj", "Мўъж"),
    ("\\bmўj", "мўъж"),
    ("\\bMЎT", "МЎЪТ"),
    ("\\bMўt", "Мўът"),
    ("\\bmўt", "мўът"),
    ("(“|”|\")([a-zA-Zа-яА-ЯўқғҳЎҚҒҲ0-9])", "«$2"),
    ("-da\\b", "dа"),
    ("-ku\\b", "ku"),
    ("-chi\\b", "chi"),
    ("-yu\\b", "yu"),
    ("-ya\\b", "ya"),
    ("-u\\b", "u"),
    ("-a\\b", "a"),
];

// special characters map
pub const TO_CYR_SUB: [(&str, &str); 8] = [
    ("ʼ([A-Z])", "Ъ$1"),
    ("ʼ([a-z])/", "ъ$1"),
    ("([ОЕAOEА])ʼ", "$1Ъ"),
    ("([оеaoeа])ʼ", "$1ъ"),
    ("\\[ь\\]([a-zа-яўқғҳ])", "$1"),
    ("\\[Ь\\]([A-ZА-ЯЎҚҒҲ])", "$1"),
    ("\\[ь\\]([^\\w])|\\[ь\\]$", "ь$1"),
    ("\\[Ь\\]([^\\w])|\\[Ь\\]$", "Ь$1"),
];

pub const TO_CYR_CORRECT: [(&str, &str); 7] = [
    ("^E|([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])E|([\\s+])E", "$1$2Э"),
    ("^e|([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])e|([\\s+])e", "$1$2э"),
    ("e", "е"),
    ("([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])Яна-да([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])", "$1Янада$2"),
    ("([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])яна-да([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])", "$1янада$2"),
    ("(\\d+)\\s+(yanvar|fevral|mart|aprel|may|iyun|iyul|avgust|sentyabr|oktyabr|noyabr|dekabr|YANVAR|FEVRAL|MART|APREL|MAY|IYUN|IYUL|AVGUST|SENTYABR|OKTYABR|NOYABR|DEKABR)", "$1-$2"),
    ("(\\d{3,4})\\s+(yil|YIL|y\\.)", "$1-$2"),
];

pub const PRE_TO_LATIN: [(&str, &str); 4] = [
    ("\"([^\"]+)\"", "“$1”"),
    ("«([^»]+)»", "“$1”"),
    ("([ДЗН])ЪЮ", "$1YU"),
    ("([дзн])ъю", "$1yu"),
];

pub const TO_LATIN: [(&str, &str); 26] = [
    ("([A-Z])Ё|Ё([A-Z])", "$1YO$2"),
    ("Ё([a-z])|Ё(\\s+)|Ё", "Yo$1$2"),
    ("([A-Z])Ч|Ч([A-Z])", "$1CH$2"),
    ("Ч([a-z])|Ч(\\s+)|Ч", "Ch$1$2"),
    ("([A-Z])Ш|Ш([A-Z])", "$1SH$2"),
    ("Ш([a-z])|Ш(\\s+)|Ш", "Sh$1$2"),
    ("([A-Z])Ю|Ю([A-Z])", "$1YU$2"),
    ("Ю([a-z])|Ю(\\s+)|Ю", "Yu$1$2"),
    ("([A-Z])Я|Я([A-Z])", "$1YA$2"),
    ("Я([a-z])|Я(\\s+)|Я", "Ya$1$2"),
    ("([AOUЕI])Ц([AOUЕI])", "$1TS$2"),
    ("([aouеi])ц([aouеi])", "$1ts$2"),
    ("Ц", "S"),
    ("ц", "s"),
    ("([^\\w])Е([A-Z])|([AOUEI])Е([A-Z])|^Е([A-Z])", "$1$3YE$2$4$5"),
    ("([^\\w])Е([a-z])|([^\\w])Е([^\\w])|^Е([a-z])|^Е([^\\w])|([^\\w])Е/u", "$1$3$7Ye$2$4$5$6"),
    ("/Е", "E"),
    ("^е|([^\\w])е|([aouei])е", "$1$2ye"),
    ("е", "e"),
    ("[ʻʼ'‘’‛′ʽ`]+", "ʼ"),
    ("([go])[ʻ|ʼ|'|‘|’|‛|′|ʽ|`]", "$1‘"),
    ("ʻʼ", "ʻ"),
    ("(\\d+)\\s+(yanvar|fevral|mart|aprel|may|iyun|iyul|avgust|sentyabr|oktyabr|noyabr|dekabr|YANVAR|FEVRAL|MART|APREL|MAY|IYUN|IYUL|AVGUST|SENTYABR|OKTYABR|NOYABR|DEKABR)", "$1-$2"),
    ("(\\d{3,4})\\s+(yil|YIL|y\\.)", "$1-$2"),
    ("\\bnuqtai nazar", "nuqtayi nazar"),
    ("\\btarjimai hol", "tarjimayi hol"),
];

pub fn to_cyrillic(text: String) -> String {
    let mut input = text;

    for (pattern, replacement) in TO_CYR {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    let re = Fancy_re::new("([a-zA-Zа-яА-ЯўқғҳЎҚҒҲʼʻ\\?\\!\\.0-9])(“|”|\")").unwrap();
    input = re.replace_all(&input, "$1»").as_ref().to_string();

    // transliterate prefix constant values of words
    for (pattern, replacement) in constants::PRE_RETRANSLIT {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    // transliterate whole constant words
    for (pattern, replacement) in constants::RETRANSLIT {
        let wrapped = String::from("\\b") + pattern;

        let text = input.clone();
        let re = regex::Regex::new(&wrapped).unwrap();
        for cap in re.captures_iter(&text) {
            if cap[0] == cap[0].to_string().to_lowercase() {
                input = re.replace(&input, replacement).parse().unwrap();
            } else if cap[0] == cap[0].to_string().to_uppercase() {
                input = re.replace(&input, replacement.to_uppercase()).parse().unwrap();
            } else if cap[0] == cap[0].to_title_case() {
                input = re.replace(&input, replacement.to_title_case()).parse().unwrap();
            }
        }
    }

    // transliterate postfix constant values of words
    for (pattern, replacement) in constants::POST_RETRANSLIT {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    // replace special characters
    for (pattern, replacement) in TO_CYR_SUB {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    // replace latin letters with cyrillic ones
    let mut i = 0;
    while i < constants::LATIN_L2C.len() {
        let re = regex::Regex::new(constants::LATIN_L2C[i]).unwrap();
        input = re.replace_all(&input, constants::CYRILLIC_L2C[i]).as_ref().to_string();
        i += 1;
    }

    // correct other cases
    for (pattern, replacement) in TO_CYR_CORRECT {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    input
}

pub fn to_latin(text: String) -> String {
    let mut input = text;

    for (pattern, replacement) in PRE_TO_LATIN {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    let mut i = 0;
    while i < constants::CYRILLIC_C2L.len() {
        let re = regex::Regex::new(constants::CYRILLIC_C2L[i]).unwrap();
        input = re.replace_all(&input, constants::LATIN_C2L[i]).as_ref().to_string();
        i += 1;
    }

    for (pattern, replacement) in TO_LATIN {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    input
}

pub fn to(text: String, alphabet: &str) -> String {
    let mut input = utils::get_wrapped_text(text);

    let alphabet = match alphabet.is_empty() {
        true => "lat",
        false => alphabet
    };

    match alphabet {
        "cyr" => input = to_cyrillic(input),
        "lat" => input = to_latin(input),
        _ => ()
    }

    let re = Fancy_re::new("[〈〉]").unwrap();
    input = re.replace_all(&input, "").to_string();

    input
}

#[cfg(test)]
mod as_tests {
    use super::*;

    #[test]
    fn to_cyrillic_test() {
        assert_eq!(to_cyrillic(String::from("g'ozal G'OZAL G'ozal geliy")), String::from("ғозал ҒОЗАЛ Ғозал гелий"));
    }

    #[test]
    fn to_latin_test() {
        assert_eq!(to_latin(String::from("ғозал ҒОЗАЛ Ғозал гелий")), String::from("g‘ozal GʼOZAL Gʼozal geliy"));
    }

    #[test]
    fn to_test() {
        assert_eq!(to(String::from("ғозал ҒОЗАЛ Ғозал гелий"), "lat"), String::from("g‘ozal GʼOZAL Gʼozal geliy"));
        assert_eq!(to(String::from("g'ozal G'OZAL G'ozal geliy"), "cyr"), String::from("ғозал ҒОЗАЛ Ғозал гелий"));
    }
}
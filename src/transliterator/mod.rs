pub(crate) mod constants;

use fancy_regex::Regex as Fancy_re;
use inflector::Inflector;
use crate::utils;

pub fn to_cyrillic(text: String) -> String {
    let mut input = text;

    for (pattern, replacement) in constants::TO_CYR {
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
    for (pattern, replacement) in constants::TO_CYR_SUB {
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
    for (pattern, replacement) in constants::TO_CYR_CORRECT {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    input
}

pub fn to_latin(text: String) -> String {
    let mut input = text;

    for (pattern, replacement) in constants::PRE_TO_LATIN {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    let mut i = 0;
    while i < constants::CYRILLIC_C2L.len() {
        let re = regex::Regex::new(constants::CYRILLIC_C2L[i]).unwrap();
        input = re.replace_all(&input, constants::LATIN_C2L[i]).as_ref().to_string();
        i += 1;
    }

    for (pattern, replacement) in constants::TO_LATIN {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacement).as_ref().to_string();
    }

    input
}

pub fn to(text: String, alphabet: &str) -> String {
    let mut input = utils::get_wrapped_text(&text);

    match alphabet {
        "cyr" => input = to_cyrillic(input),
        "lat" => input = to_latin(input),
        _ => input = to_latin(input)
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
pub(crate) mod constants;

use inflector::Inflector;
use crate::utils;

pub fn to_cyrillic(text: String) -> String {
    let mut input = text;

    input = replace_pairs(&input, Box::new(constants::TO_CYR));

    let re = regex::Regex::new("([a-zA-Zа-яА-ЯўқғҳЎҚҒҲʼʻ?!.0-9])(“|”|\")").unwrap();
    input = re.replace_all(&input, "$1»").as_ref().to_string();

    input = replace_pairs(&input, Box::new(constants::PRE_RETRANSLIT));

    // replace constant words from constants::RETRANSLIT
    input = retransliterate(&input);

    input = replace_pairs(&input, Box::new(constants::POST_RETRANSLIT));
    input = replace_pairs(&input, Box::new(constants::TO_CYR_SUB));
    input = replace_letters(&input, Box::new(constants::LATIN_L2C), Box::new(constants::CYRILLIC_L2C));
    input = replace_pairs(&input, Box::new(constants::TO_CYR_CORRECT));

    input
}

pub fn to_latin(text: String) -> String {
    let mut input = text;

    input = replace_pairs(&input, Box::new(constants::PRE_TO_LATIN));

    input = replace_letters(&input, Box::new(constants::CYRILLIC_C2L), Box::new(constants::LATIN_C2L));

    input = replace_pairs(&input, Box::new(constants::TO_LATIN));

    input
}

pub fn to(text: String, alphabet: &str) -> String {
    // wrapping special text with 〈〉 to avoid correction and transliteration (emails, usernames, URLs)
    let mut input = utils::get_wrapped_text(&text);

    // transliterate to specified language passed as argument
    match alphabet {
        "cyr" => input = to_cyrillic(input),
        "lat" => input = to_latin(input),
        _ => input = to_latin(input)
    }

    // unwrap special text
    let re = regex::Regex::new("[〈〉]").unwrap();
    input = re.replace_all(&input, "").to_string();

    input
}

fn replace_pairs(input: &str, constant: Box<[(&str, &str)]>) -> String {
    let mut input = input.to_string();

    for (pattern, replacement) in constant.as_ref() {
        let re = regex::Regex::new(pattern).unwrap();
        input = re.replace_all(&input, *replacement).as_ref().to_string();
    }

    input
}

fn replace_letters(input: &str, input_alphabet: Box<[&str]>, output_alphabet: Box<[&str]>) -> String {
    let mut input = input.to_string();

    let mut i = 0;
    while i < input_alphabet.len() {
        let re = regex::Regex::new(input_alphabet[i]).unwrap();
        input = re.replace_all(&input, output_alphabet[i]).as_ref().to_string();
        i += 1;
    }

    input
}

fn retransliterate(input: &str) -> String {
    let mut input = input.to_string();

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
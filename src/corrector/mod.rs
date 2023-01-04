use regex::Regex;
use pcre::{CompileOption, Pcre};
use enum_set::EnumSet;

/*const  MODIFIERS: [&str; 5] = [
  ("r\"\\b[A-Z]+[a-z]+[A-Z]+[a-z]*(\\b)|(\\b)[A-Z]{2,}[a-z]*\\b\":"),
  ("r\"([aouei]g|[aouei]g‘)\\-(a|u)\\b\":$1г$2"),
  ("r\"\\-(a|ku|yu|u|da|ya|chi)\\b\":"),
  ("r\"\\-\": "),
  ("r\"([^a-zA-Z\\-‘’])\\b\":$1"),
];*/

const CORRECT: [&str; 9] = [
    ("ʻ|ʼ|'|‘|’|‛|′|ʽ|` ʼ"),
    ("G[ʻʼ'‘’‛′ʽ`] G‘"),
    ("g[ʻʼ'‘’‛′ʽ`] g‘"),
    ("O[ʻʼ'‘’‛′ʽ`] O‘"),
    ("o[ʻʼ'‘’‛′ʽ`] o‘"),
    ("([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])Яна-да([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ]) $1Янада$2"),
    ("([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ])яна-да([^БВГДЕЁЖЗИЙКЛМНПРСТФХЦЧШЪЫЬЭЮЯЎҚҒҲбвгдеёжзийклмнпрстфхцчшъыьэюяўқғҳ]) $1янада$2"),
    ("(\\d+)\\s+(yanvar|fevral|mart|aprel|may|iyun|iyul|avgust|sentyabr|oktyabr|noyabr|dekabr|YANVAR|FEVRAL|MART|APREL|MAY|IYUN|IYUL|AVGUST|SENTYABR|OKTYABR|NOYABR|DEKABR) $1-$2"),
    ("(\\d{3,4})\\s+(yil|YIL|y\\.) $1-$2"),
];

/*const  OTHER: [&str; 3] = [
  ("([\\w-]+(?:\\.[\\w-]+)*)@((?:[\\w-]+\\.)*\\w[\\w-]{0,66})\\.([a-z]{2,6}(?:\\.[a-z]{2})?)/i $0"),
  ("\\b(?:(?:https?|ftp|file|ssh):\\/\\/|www\\.|ftp\\.)[-A-Z0-9+&@#\\/%=~_|$?!:,.]*[A-Z0-9+&@#\\/%=~_|$]/i $0"),
  ("(?!〈.*)@(?!.*\\-\\-|.*\\-$)[a-zA-Z0-9][\\w-]+[a-zA-Z0-9]{0,39}(?!.*〉) $0")
];*/

pub fn remove_modifiers(text: String) -> String {
    let mut input = text;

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

pub fn correct(text: String) -> String {
    let mut input: String = text;

    for pair in CORRECT.into_iter() {
        let pattern = pair.split_whitespace().next().unwrap();
        let replacer = pair.split_whitespace().last().unwrap();

        let re = Regex::new(pattern).unwrap();
        input = re.replace_all(&input, replacer).as_ref().to_string();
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

pub fn correct_other(text: String) -> String {
    let mut input: String = text;
    let mut compile_options: EnumSet<CompileOption> = EnumSet::new();
    compile_options.insert(CompileOption::Multiline);

    //  wrap mail addresses with brackets
    let mut re: Pcre = Pcre::compile_with_options("([\\w-]+(?:\\.[\\w-]+)*)@((?:[\\w-]+\\.)*\\w[\\w-]{0,66})\\.([a-z]{2,6}(?:\\.[a-z]{2})?)", &compile_options).unwrap();
    let matches = re.matches(&input);

    let mut replaced = input.clone();

    for m in matches {
        let captured = String::from(m.group(0));
        let replacement = String::from("〈") + &*captured + "〉";
        replaced = replaced.replace(&captured, &replacement);
    }

    // wrap URLs with brackets
    input = replaced.clone();
    let mut re: Pcre = Pcre::compile_with_options("(?i)\\b(?:(?:https?|ftp|file|ssh):\\/\\/|www\\.|ftp\\.)[-A-Z0-9+&@#\\/%=~_|$?!:,.]*[A-Z0-9+&@#\\/%=~_|$]", &compile_options).unwrap();
    let matches = re.matches(&input);

    for m in matches {
        let captured = String::from(m.group(0));
        let replacement = String::from("〈") + &*captured + "〉";
        replaced = replaced.replace(&captured, &replacement);
    }

    // wrap usernames
    input = replaced.clone();

    // filter out already wrapped text pieces
    let mut filtered = input.clone();
    let mut re = Pcre::compile("〈.*〉").unwrap();
    let matches = re.matches(&input);

    for m in matches {
        let captured = String::from(m.group(0));
        filtered = filtered.replace(&captured, "");
    }

    let mut re: Pcre = Pcre::compile_with_options("@[a-zA-Z0-9][\\w-]+[a-zA-Z0-9]{0,39}", &compile_options).unwrap();
    let matches = re.matches(&filtered);

    let mut to_replace: Vec<String> = vec![];
    for m in matches {
        let captured = String::from(m.group(0));
        if captured.contains("--") || captured.contains('-') {
            continue;
        }
        to_replace.push(captured.clone());
    }

    //replace wrapped usernames in final text
    for word in to_replace {
        let replacement = "〈".to_string() + &word + "〉";
        input = input.replace(&word, &replacement);
    }

    /*let  left = replaced.clone();
    let re = Fancy_re::new(r"([^〈〉](?![^〈]*〉))+").unwrap();
    let  captures = re.captures(&left).unwrap().unwrap();

    let  thing = captures[0].to_string();
    let  replacement = correct(thing);
    replaced = re.replace(&replaced, replacement).as_ref().to_string();*/

    /*let re = Regex::new("[〈〉]").unwrap();
    replaced = re.replace_all(&replaced, "").as_ref().to_string();*/

    //replaced
    input
}

#[cfg(test)]
mod as_tests {
    use super::*;

    #[test]
    fn remove_modifiers_test() {
        assert_eq!(remove_modifiers(String::from("stul- stul-ku")), String::from("stul  stul"));
    }

    #[test]
    fn correct_test() {
        assert_eq!(correct(String::from("2022-йил 12 yanvar")), String::from("2022 йил 12-yanvar"));
    }

    #[test]
    fn correct_other_test() {
        assert_eq!(correct_other(String::from("@kiskis @hello nyan@mail.uz nya@mail.uz https://nyan.com go'zal @crystalny")),
                   String::from("〈@kiskis〉 〈@hello〉 〈nyan@mail.uz〉 〈nya@mail.uz〉 〈https://nyan.com〉 go'zal 〈@crystalny〉"));
    }
}
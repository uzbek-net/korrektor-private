use pcre::Pcre;

pub fn get_wrapped_text(text: String) -> String {
    let mut text = text;

    //  wrap mail addresses with brackets
    let mut re: Pcre = Pcre::compile("([\\w-]+(?:\\.[\\w-]+)*)@((?:[\\w-]+\\.)*\\w[\\w-]{0,66})\\.([a-z]{2,6}(?:\\.[a-z]{2})?)").unwrap();
    let matches = re.matches(&text);

    let mut replaced = text.clone();

    for m in matches {
        let captured = String::from(m.group(0));
        let replacement = String::from("〈") + &*captured + "〉";
        replaced = replaced.replace(&captured, &replacement);
    }

    // wrap URLs with brackets
    text = replaced.clone();
    let mut re: Pcre = Pcre::compile("(?i)\\b(?:(?:https?|ftp|file|ssh):\\/\\/|www\\.|ftp\\.)[-A-Z0-9+&@#\\/%=~_|$?!:,.]*[A-Z0-9+&@#\\/%=~_|$]").unwrap();
    let matches = re.matches(&text);

    for m in matches {
        let captured = String::from(m.group(0));
        let replacement = String::from("〈") + &*captured + "〉";
        replaced = replaced.replace(&captured, &replacement);
    }

    // wrap usernames
    text = replaced;

    let mut re: Pcre = Pcre::compile("(?!〈.*)@(?!.*\\-\\-|.*\\-$)[a-zA-Z0-9][\\w-]+[a-zA-Z0-9]{0,39}").unwrap();
    let matches = re.matches(&text);

    let mut to_replace: Vec<String> = vec![];
    for m in matches {
        let captured = String::from(m.group(0));
        to_replace.push(captured.clone());
    }

    for word in to_replace {
        let replacement = "〈".to_string() + &word + "〉";
        text = text.replace(&word, &replacement);
    }

    text
}

#[cfg(test)]
pub mod as_tests {
    use super::*;

    #[test]
    fn get_wrapped_text_test() {
        assert_eq!(get_wrapped_text(String::from("@ki-d @ki- @hello nyan@mail.uz nya@mail.uz https://nyan.com go'zal @crystalny")),
        String::from("〈〈@ki-〉d〉 〈@ki-〉 〈@hello〉 〈nyan〈〈@mail〉〉.uz〉 〈nya〈〈@mail〉〉.uz〉 〈https://nyan.com〉 go'zal 〈@crystalny〉"));
    }
}
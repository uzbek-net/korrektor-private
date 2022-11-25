const LATIN_EXP: [(&str, &str); 7] = [
  ("singil", "si-ngil"),
  ("dengiz", "de-ngiz"),
  ("pešayvon", "pe-shayvon"),
  ("pešona", "pe-shona"),
  ("maishat", "mai-shat"),
  ("išingizni", "ishi-ngiz-ni"),
  ("išingizda", "ishi-ngiz-da"),
];

const CYRILLIC_EXP: [(&str, &str); 0] = [];

const A_CORRECT: [(&str, &str); 5] = [
  ("g[ʻʼ'‘’‛′ʽ`]", "ğ"),
  ("o[ʻʼ'‘’‛′ʽ`]", "ŏ"),
  ("ʻ|ʼ|'|‘|’|‛|′|ʽ|`", "ʼ"),
  ("sh", "š"),
  ("ch", "č")
];

fn a_correct(text: String) -> String {
  let mut input = text;
  input = input.to_lowercase();

  for (pattern, replacement) in A_CORRECT {
	let re = regex::Regex::new(pattern).unwrap();
	input = re.replace_all(&input, replacement).as_ref().to_string();
  }

  input
}

#[cfg(test)]
mod  as_tests {
  use crate::tokenize::a_correct;

  #[test]
  fn a_correct_test(){
    assert_eq!(a_correct(String::from("G'g' O'o' ShSHsh ChCHch ʻʼ'‘’‛′ʽ`")), String::from("ğğ ŏŏ ššš ččč ʼʼʼʼʼʼʼʼʼ"));
  }
}
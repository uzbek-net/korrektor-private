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

const I_CORRECT: [(&str, &str); 4] = [
  ("ğ", "gʻ"),
  ("ŏ", "o‘"),
  ("š", "sh"),
  ("č", "ch")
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

fn i_correct(text: String) -> String {
  let mut input = text;

  for (pattern, replacement) in I_CORRECT {
    let re = regex::Regex::new(pattern).unwrap();
    input = re.replace_all(&input, replacement).as_ref().to_string();
  }

  input
}

fn  create_map(array: Box<[(&str, &str)]>) {

}

fn element_at_index(array: Box<[String]>, i: usize) -> String{
  if  i < array.len() {
    array[i].clone()
  } else { String::from("") }
}

#[cfg(test)]
mod  as_tests {
  use super::*;

  #[test]
  fn a_correct_test(){
    assert_eq!(a_correct(String::from("G'g' O'o' ShSHsh ChCHch ʻʼ'‘’‛′ʽ`")), String::from("ğğ ŏŏ ššš ččč ʼʼʼʼʼʼʼʼʼ"));
  }

  #[test]
  fn i_correct_test(){
    assert_eq!(i_correct(String::from("ğ ŏ š č")), String::from("gʻ o‘ sh ch"));
  }
}
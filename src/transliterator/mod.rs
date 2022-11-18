pub(crate) mod translit_constants;
use fancy_regex::Regex as Fancy_re;
use inflector::Inflector;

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

pub fn to_cyrillic(text: String) -> String {
  let mut input = text;

  for (pattern, replacement) in TO_CYR {
	let re = regex::Regex::new(pattern).unwrap();
	input = re.replace_all(&input, replacement).as_ref().to_string();
  }

  let re = Fancy_re::new("([a-zA-Zа-яА-ЯўқғҳЎҚҒҲʼʻ\\?\\!\\.0-9])(“|”|\")").unwrap();
   input = re.replace_all(&input, "$1»").as_ref().to_string();

  // TODO: probably replace_parts needs to be implemented
  for (pattern, replacement) in translit_constants::PRE_RETRANSLIT {
	let re = regex::Regex::new(pattern).unwrap();
	input = re.replace_all(&input, replacement).as_ref().to_string();
  }

  // TODO: probably replace_words_l2c needs to be implemented
  for (pattern, replacement) in translit_constants::RETRANSLIT {
	let wrapped = String::from("\\b") + pattern;

	let text = input.clone();
	let re = regex::Regex::new(&wrapped).unwrap();
	for cap in re.captures_iter(&text) {
	  if cap[0] == cap[0].to_string().to_lowercase() {
		input = re.replace(&input, replacement).parse().unwrap();
	  } else if cap[0] == cap[0].to_string().to_uppercase() {
		input = re.replace(&input, replacement.to_uppercase()).parse().unwrap();
	  }
	  else if cap[0] == cap[0].to_title_case() {
		input = re.replace(&input, replacement.to_title_case()).parse().unwrap();
	  }
	}
  }

  for (pattern, replacement) in translit_constants::POST_RETRANSLIT {
	let re = regex::Regex::new(pattern).unwrap();
	input = re.replace_all(&input, replacement).as_ref().to_string();
  }

  input
}

#[cfg(test)]
mod as_tests {
  use crate::transliterator::to_cyrillic;

  #[test]
  fn to_cyrillic_test() {
	assert_eq!(to_cyrillic(String::from("g'ozal G'OZAL G'ozal")), String::from("ғozal ҒOZAL Ғozal"));
  }
}
pub(crate) mod translit_constants;

pub const TO_CYR: [(&str, &str); 20] = [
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
  ("([a-zA-Zа-яА-ЯўқғҳЎҚҒҲʼʻ\\?\\!\\.0-9])(“|”|\")", "$1»"),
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

  input
}
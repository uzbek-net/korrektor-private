use pcre::Pcre;

pub  fn  word_frequency(text: String) -> String {
  let  mut input = text;

  let mut re = Pcre::compile(r"[\p{Cyrillic}|\p{Latin}|0-9|\-_]+").unwrap();
  let matches = re.matches(&input);

  if matches.count()>0 {
	let  mut text: Vec<&str> = input.split_whitespace().collect();
	
  }

  input
}
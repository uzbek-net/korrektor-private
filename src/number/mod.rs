pub(crate) mod number_constants;

static MAIN_NUM:i32 = 0;

pub fn cw(number: i32) -> String {
  //find number to word in constants 0 to 19
  if number == 0 {
	return if MAIN_NUM > 1 {
	  String::from("")
	} else { String::from("nol") }
  }
  else if number < 20 {
	let index = (number - 1) as usize;
	return number_constants::NUM_1_TO_19[index].1.to_string();
  }
  // find number to word from 0 to 100
  else if number < 100 {
	let index: usize = (number / 10 - 2) as usize;
	return number_constants::TEEN[index].1.to_string() + " " + &cw(number % 10);
  }
  // find number to word from 0 to 1000
  else if number < i32::pow(10,3) {
	return one(number, 2)
  }

  let mut i = 4;
  while i < 27 {
	if number < i32::pow(10, i) { break; }
	i += 1;
  }

  if number % i as i32 != 0 {
	hundred(number, i - (i % 3))
  }
  else{
	one(number, i - 3)
  }
}

fn  base (number: i32, power: u32) -> String {
  let base = cw(number/i32::pow(10,power));
  let  mult_tuple = number_constants::MULT.iter().find(|x| x.0 == power as i32);
  let  mult = match mult_tuple {
	Some(tuple) => tuple.1,
	None => panic!("Such multiplication value is not found!")
  };

  base + " " + mult
}

fn  one(number: i32, power: u32) -> String {
  let  y  = number % i32::pow(10, power);
  let  s = cw(y);
  let  separator =
	  if power == 2 && !s.is_empty() { " " }
	  else if y < 100 {
   		  if y == 0 { "" } else { " " }
   		} else { " " };

  base(number, power) + separator + &s
}

fn  hundred (number: i32, power: u32) -> String {
  let  y = number % i32::pow(10, power);
  let  sep = if y < 100 {
	if y == 0 { "" } else { " " }
  } else { " " };

  String::from(", ") + &base(number, power) + sep + &cw(y)
}

#[cfg(test)]
mod  as_tests {
  use super::*;

  #[test]
  fn base_test() {

	assert_eq!(base(532, 2), String::from("besh yuz"));
  }

  fn  one_test() {
	assert_eq!(one(532, 2), String::from("besh yuz"));
  }

  #[test]
  fn  cw_test() {
	assert_eq!(cw(32), String::from("o‘ttiz ikki"));
  }
}
/*use std::cell::RefCell;

pub(crate) mod number_constants;

struct Number {
  value: RefCell<i64>,
}

static NUMBER: Number = Number { value: RefCell::new(0) };

impl Number {
  pub fn to_word(number: i64) -> String {
	let number = i64::abs(number);

	*NUMBER.value.borrow_mut() = number;

	String::new()
  }

  pub fn cw(number: i64) -> String {
	//find number to word in constants 0 to 19
	if number == 0 {
	  return if *NUMBER.value > 1 {
		String::from("")
	  } else { String::from("nol") };
	} else if number < 20 {
	  let index = (number - 1) as usize;
	  return number_constants::NUM_1_TO_19[index].1.to_string();
	}
	// find number to word from 0 to 100
	else if number < 100 {
	  let index: usize = (number / 10 - 2) as usize;
	  return number_constants::TEEN[index].1.to_string() + " " + &Number::cw(number % 10);
	}
	// find number to word from 0 to 1000
	else if number < i64::pow(10, 3) {
	  return Number::one(number, 2);
	}

	let mut i = 4;
	while i < 27 {
	  if number < i64::pow(10, i) { break; }
	  i += 1;
	}

	if i % 3 != 0 {
	  Number::hundred(number, i - (i % 3))
	} else {
	  Number::one(number, i - 3)
	}
  }

  fn base(number: i64, power: u32) -> String {
	let base = Number::cw(number / i64::pow(10, power));
	let mult_tuple = number_constants::MULT.iter().find(|x| x.0 == power as i32);
	let mult = match mult_tuple {
	  Some(tuple) => tuple.1,
	  None => panic!("Such multiplication value is not found! power is {power}")
	};

	base + " " + mult
  }

  fn one(number: i64, power: u32) -> String {
	let y = number % i64::pow(10, power);
	let s = Number::cw(y);
	let separator =
		if power == 2 && !s.is_empty() { " " } else if y < 100 {
		  if y == 0 { "" } else { " " }
		} else { " " };

	Number::base(number, power) + separator + &s
  }

  fn hundred(number: i64, power: u32) -> String {
	let y = number % i64::pow(10, power);
	let sep = if y < 100 {
	  if y == 0 { "" } else { " " }
	} else { " " };

	String::from(", ") + &Number::base(number, power) + sep + &Number::cw(y)
  }
}

#[cfg(test)]
mod as_tests {
  use super::*;

  #[test]
  fn base_test() {
	assert_eq!(Number::base(532, 2), String::from("besh yuz"));
  }

  #[test]
  fn one_test() {
	assert_eq!(Number::one(532, 2), String::from("besh yuz o‘ttiz ikki"));
  }

  #[test]
  fn hundred_test() {
	assert_eq!(Number::hundred(3456, 3), String::from(", uch ming to‘rt yuz ellik olti"));
  }

  #[test]
  fn cw_test() {
	assert_eq!(Number::cw(0), String::from("nol"));
	assert_eq!(Number::cw(9), String::from("to‘qqiz"));
	assert_eq!(Number::cw(32), String::from("o‘ttiz ikki"));
	assert_eq!(Number::cw(124), String::from("bir yuz yigirma to‘rt"));
	assert_eq!(Number::cw(3456), String::from(", uch ming to‘rt yuz ellik olti"));
  }
}*/
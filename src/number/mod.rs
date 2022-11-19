pub(crate) mod number_constants;

pub fn cw(number: i32) -> String {
  //find number to word in constants 0 to 19
  if 0 < number && number < 20 {
	let index = (number - 1) as usize;
	return number_constants::NUM_1_TO_19[index].1.to_string();
  }
  // find number to word from 0 to 100
  else if number < 100 {
	let index: usize = (number / 2 - 2) as usize;
	return number_constants::TEEN[index].1.to_string() + " " + &cw(number % 10);
  }
  // find number to word from 0 to 1000
  else if number < (10 ^ 3) {

  }

  String::new()
}

fn  one(number: i32, power: i32) -> String {
  let  x  = ( number % (10^power) ) % (10^power);
  let  y = cw(x);

  String::new()
}
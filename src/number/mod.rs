pub(crate) mod number_constants;

// TODO: 12.024 what to do with 0 and fraction?
pub fn to_word(input: String) -> String {
    let mut result = String::new();

    let input_vec: Vec<&str> = input.split('.').collect();
    if input_vec.len() > 2 { panic!("Invalid input: number can not contain more than one . character") }

    let number_first: i64 = match input_vec[0].trim().parse() {
        Ok(num) => num,
        Err(_) => panic!("Could not parse input into number")
    };

    result = result + &cw(number_first);

    if input_vec.len() > 1 {
        let number_second: i64 = match input_vec[1].trim().parse() {
            Ok(num) => num,
            Err(_) => panic!("Could not parse input into number")
        };

        result = result + " butun " + &cw(number_second);
    }

    result
}

pub fn cw(number: i64) -> String {
    //find number to word in constants 0 to 19
    if number == 0 {
        return String::from("nol");
    } else if number < 20 {
        let index = (number - 1) as usize;
        return number_constants::NUM_1_TO_19[index].1.to_string();
    }
    // find number to word from 0 to 100
    else if number < 100 {
        let index: usize = (number / 10 - 2) as usize;
        return number_constants::TEEN[index].1.to_string() + " " + &cw(number % 10);
    }
    // find number to word from 0 to 1000
    else if number < i64::pow(10, 3) {
        return one(number, 2);
    }

    let mut i = 4;
    while i < 27 {
        if number < i64::pow(10, i) { break; }
        i += 1;
    }

    if i % 3 != 0 {
        hundred(number, i - (i % 3))
    } else {
        one(number, i - 3)
    }
}

fn base(number: i64, power: u32) -> String {
    let base = cw(number / i64::pow(10, power));
    let mult_tuple = number_constants::MULT.iter().find(|x| x.0 == power as i32);
    let mult = match mult_tuple {
        Some(tuple) => tuple.1,
        None => panic!("Such multiplication value is not found! power is {power}")
    };

    base + " " + mult
}

fn one(number: i64, power: u32) -> String {
    let y = number % i64::pow(10, power);
    let s = cw(y);
    let separator =
        if power == 2 && !s.is_empty() { " " } else if y < 100 {
            if y == 0 { "" } else { " " }
        } else { " " };

    base(number, power) + separator + &s
}

fn hundred(number: i64, power: u32) -> String {
    let y = number % i64::pow(10, power);
    let sep = if y < 100 {
        if y == 0 { "" } else { " " }
    } else { " " };

    String::new() + &base(number, power) + sep + &cw(y)
}

#[cfg(test)]
mod as_tests {
    use super::*;

    #[test]
    fn base_test() {
        assert_eq!(base(532, 2), String::from("besh yuz"));
    }

    #[test]
    fn one_test() {
        assert_eq!(one(532, 2), String::from("besh yuz o‘ttiz ikki"));
    }

    #[test]
    fn hundred_test() {
        assert_eq!(hundred(3456, 3), String::from("uch ming to‘rt yuz ellik olti"));
    }

    #[test]
    fn cw_test() {
        assert_eq!(cw(0), String::from("nol"));
        assert_eq!(cw(9), String::from("to‘qqiz"));
        assert_eq!(cw(32), String::from("o‘ttiz ikki"));
        assert_eq!(cw(104), String::from("bir yuz to‘rt"));
        assert_eq!(cw(1024), String::from("bir ming yigirma to‘rt"));
        assert_eq!(cw(3456), String::from("uch ming to‘rt yuz ellik olti"));
    }

    #[test]
    fn to_word_test() {
        assert_eq!(to_word("1024".to_string()), String::from("bir ming yigirma to‘rt"));
        assert_eq!(to_word("10.24".to_string()), String::from("o‘n butun yigirma to‘rt"));
    }
}
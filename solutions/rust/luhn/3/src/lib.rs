#[must_use]
pub fn is_valid(code: &str) -> bool {
    let mut running_sum = 0;
    let mut at_least_two = false;
    for (i, digit) in code.chars().filter(|&c| c != ' ').rev().enumerate() {
        let Some(mut digit) = digit.to_digit(10) else {
            return false;
        };
        if i % 2 == 1 {
            digit = match digit {
                0 => 0,
                1 => 2,
                2 => 4,
                3 => 6,
                4 => 8,
                5 => 1,
                6 => 3,
                7 => 5,
                8 => 7,
                9 => 9,
                _ => unreachable!("Only a single digit"),
            }
        }
        if i == 1 {
            at_least_two = true;
        }
        running_sum = (running_sum + digit) % 10;
    }
    at_least_two && running_sum == 0
}

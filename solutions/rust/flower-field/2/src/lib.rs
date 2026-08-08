#[must_use]
pub fn annotate(garden: &[&str]) -> Vec<String> {
    let garden_length = garden.len();
    let mut annotated_garden = Vec::with_capacity(garden_length);
    for (x, row) in garden.iter().enumerate() {
        let row_length = row.len(); // Really this could be outside the for loop as well, but then we'd have to check for empty first
        let mut annotated_row = String::with_capacity(row_length);
        for (y, square) in row.chars().enumerate() {
            if square == '*' {
                annotated_row.push('*');
                continue;
            }
            let count = (x.saturating_sub(1)..=(x + 1).min(garden_length - 1))
                .flat_map(|i| {
                    garden[i][y.saturating_sub(1)..=(y + 1).min(row_length - 1)]
                        .bytes()
                        .filter(|byte| byte == &b'*')
                })
                .count() as u8;
            if count >0 {
                annotated_row.push(char::from(count + b'0'));
            } else {
                annotated_row.push(' ');
            }
        }
        annotated_garden.push(annotated_row);
    }
    annotated_garden
}

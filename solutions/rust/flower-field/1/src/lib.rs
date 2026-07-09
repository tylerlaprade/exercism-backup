#[must_use]
pub fn annotate(garden: &[&str]) -> Vec<String> {
    let mut annotated_garden = Vec::new();
    for (x, row) in garden.iter().enumerate() {
        let mut annotated_row = Vec::new();
        for (y, square) in row.chars().enumerate() {
            if square == '*' {
                annotated_row.push('*');
                continue;
            }
            let mut count = 0;
            for offset in 0..9 {
                if offset == 4 {continue;}
                let (i, j) = (x + offset % 3, y + offset / 3);
                if i==0 || j==0 || i > garden.len() || j > row.len() || (i == x+1 && j == y+1) {
                    continue;
                }
                if garden[i-1].as_bytes().get(j-1).unwrap() == &b'*' {
                    count += 1;
                }
            }
            if count > 0 {
                annotated_row.push(char::from_digit(count, 10).unwrap());
            } else {
                annotated_row.push(' ');
            }
        }
        annotated_garden.push(annotated_row.into_iter().collect());
    }
    annotated_garden
}

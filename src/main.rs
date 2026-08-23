fn rot13(input: &str) -> String {
    input.chars().map(|c| {
        match c {
            'a'..='m' | 'A'..='M' => ((c as u8) + 13) as char,
            'n'..='z' | 'N'..='Z' => ((c as u8) - 13) as char,
            _ => c
        }
    }).collect()
}

fn main() {
    println!("ROT13 of 'Hello': {}", rot13("Hello"));
}

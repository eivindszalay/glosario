use std::io::{self};
use csv::ReaderBuilder;
use rand::seq::IndexedRandom;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Word(String, String);

fn main() {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_path("src/words.csv").unwrap();

    let words: Vec<Word> = rdr.deserialize().collect::<Result<_, _>>().unwrap();

    loop {
        if let Some(word) = words.choose(&mut rand::rng()) {
            println!("{}", &word.0);

            let mut input = String::new();
            let _ = io::stdin().read_line(&mut input);
            
            println!("{}", &word.1);
            println!();
        }
    }
}

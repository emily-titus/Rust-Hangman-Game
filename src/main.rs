use std::io;
const MAX_WRONG_GUESSES: usize = 6;

fn reveal_letter(secret_word: &str, hidden_word: &mut Vec<char>, guessed_letter: char) -> bool {
    let mut found = false;

    for (index, letter) in secret_word.chars().enumerate() {
        if letter == guessed_letter {
            hidden_word[index] = guessed_letter;
            found = true;
        }
    }
    found
}

fn read_guess() -> Option<char> {
    let mut input = String::new();

    io::stdin().read_line(&mut input).ok()?;

    let mut characters = input.trim().chars();

    match (characters.next(), characters.next()) {
        (Some(letter), None) if letter.is_alphabetic() => Some(letter.to_ascii_lowercase()),
        _ => None,
    }
}

fn draw_hangman(wrong_guesses: usize) {
    let drawing = match wrong_guesses {
        0 => "  +---+\n  |   |\n      |\n      |\n      |\n=========",
        1 => "  +---+\n  |   |\n  O   |\n      |\n      |\n=========",
        2 => "  +---+\n  |   |\n  O   |\n  |   |\n      |\n=========",
        3 => "  +---+\n  |   |\n  O   |\n /|   |\n      |\n=========",
        4 => "  +---+\n  |   |\n  O   |\n /|\\  |\n      |\n=========",
        5 => "  +---+\n  |   |\n  O   |\n /|\\  |\n /    |\n=========",
        _ => "  +---+\n  |   |\n  O   |\n /|\\  |\n / \\  |\n=========",
    };

    println!("{drawing}");
}

fn main() {
    let secret_word = "strawberry";

    let mut guessed_letters: Vec<char> = Vec::new();
    let mut hidden_word: Vec<char> = Vec::new();

    for _letter in secret_word.chars() {
        hidden_word.push('_');
    }

    let mut wrong_guesses: usize = 0;
    println!("The word has {} letters", secret_word.len());

    loop {
        draw_hangman(wrong_guesses);

        println!("\nHidden word: {:?}", hidden_word);
        println!("Guessed letters: {:?}", guessed_letters);
        println!("Guess a letter: ");

        match read_guess() {
            Some(letter) => {
                guessed_letters.push(letter);
                let was_found = reveal_letter(secret_word, &mut hidden_word, letter);

                if !was_found {
                    wrong_guesses += 1;
                }
                println!("Wrong Guesses: {wrong_guesses}/{MAX_WRONG_GUESSES}");
            }
            None => {
                println!("Please enter exactly one letter");
                continue;
            }
        }
        println!("After guessing: {:?}", hidden_word);

        if !hidden_word.contains(&'_') {
            println!("You won! The word was {secret_word}");
            break;
        }

        if wrong_guesses >= MAX_WRONG_GUESSES {
            draw_hangman(wrong_guesses);
            println!("Game Over! The secret word was {secret_word}");
            break;
        }
    }
}

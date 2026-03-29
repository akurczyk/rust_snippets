/// ## 4. Ownership & borrowing
/// 
/// **Word statistics**
/// Write a function `word_stats(text: &str) -> (usize, usize, usize)` that returns (word count, char count, longest word length) without taking ownership of the string.
/// - Write a second function `longest_word<'a>(text: &'a str) -> &'a str` that returns a string slice to the longest word (no allocation).
/// - In `main`, demonstrate that the original `String` is still usable after calling both functions.
/// - Try creating one mutable and one immutable reference at the same time and observe the compiler error, then fix it.
/// 
/// **Target features:** `&str`, `&String`, string slices, lifetime annotations (`'a`), multiple borrows, move vs borrow.

fn word_stats(text: &str) -> (usize, usize, usize) {
    let word_count = text.split_whitespace().count();
    let char_count = text.chars().count();

    let mut longest_word_length = 0;
    for word in text.split_whitespace() {
        let current_word_length = word.chars().count();
        if current_word_length > longest_word_length {
            longest_word_length = current_word_length;
        }
    }

    (word_count, char_count, longest_word_length)
}

fn get_longest_word<'a>(text: &'a str) -> &'a str {
    // text.split_whitespace()
    //     .max_by_key(|w| w.len())
    //     .unwrap_or("")

    let mut longest_start = 0;
    let mut longest_end = 0;
    let mut word_start = None;

    for (i, c) in text.char_indices() {
        if c.is_whitespace() {
            if let Some(start) = word_start {
                if i - start > longest_end - longest_start {
                    longest_start = start;
                    longest_end = i;
                }
                word_start = None;
            }
        } else if word_start.is_none() {
            word_start = Some(i);
        }
    }

    if let Some(start) = word_start {
        let end = text.len();
        if end - start > longest_end - longest_start {
            longest_start = start;
            longest_end = end;
        }
    }
    
    &text[longest_start..longest_end]
}

fn main() {
    let text = "Taki sobie ciąg znaków, tekst jakiś chyba?";
    let word_count;
    let char_count;
    let longest_word_length;
    let longest_word;

    println!("Before running stats: {}", text);
    (word_count, char_count, longest_word_length) = word_stats(&text);
    println!("After running stats and before get_longest_word: {}", text);
    longest_word = get_longest_word(text);
    println!("After running get_longest_word: {}", text);
    println!();

    println!("Word count:          {:>4}", word_count);
    println!("Char count:          {:>4}", char_count);
    println!("Longest word length: {:>4}", longest_word_length);
    println!();

    println!("Longest word: {}", longest_word);
}

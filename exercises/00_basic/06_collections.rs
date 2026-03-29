/// ## 7. Collections
/// 
/// **Student grade tracker**
/// - Store student names and scores in a `HashMap<String, Vec<u32>>` (a student can have multiple scores).
/// - Write functions:
///   - `add_score(map: &mut HashMap<…>, name: &str, score: u32)` — use the entry API
///   - `average(scores: &[u32]) -> f64`
///   - `top_student(map: &HashMap<…>) -> Option<(&str, f64)>`
/// - Collect all averages into a `Vec<(String, f64)>`, sort it by score descending, and print a leaderboard.
/// 
/// **Target features:** `HashMap`, entry API (`or_insert_with`), `Vec`, `sort_by`, `Option`, iterators (`.iter()`, `.map()`, `.max_by()`).

use std::collections::HashMap;

fn add_score(map: &mut HashMap<String, Vec<u32>>, name: &str, score: u32) {
    map.entry(name.to_string())
        .or_insert_with(Vec::new)
        .push(score);
}

fn average(scores: &[u32]) -> f64 {
    if scores.len() == 0 {
        0.0
    } else {
        let mut sum = 0.0;
        for score in scores {
            sum += *score as f64;
        }
        sum / scores.len() as f64
    }
}

fn top_student(map: &HashMap<String, Vec<u32>>) -> Option<(&str, f64)> {
    let mut top_score = 0.0;
    let mut top_student = None;
    for (k, v) in map {
        let avg = average(&v);
        if avg > top_score {
            top_score = avg;
            top_student = Some(k.as_str());
        }
    }
    if let Some(name) = top_student {
        Some((name, top_score))
    } else {
        None
    }
}

fn main() {
    let mut students: HashMap<String, Vec<u32>> = HashMap::new();
    students.insert(String::from("Anna Wanna"), vec![2, 3, 4, 5]);
    students.insert(String::from("Aneta Haerka"), vec![2, 2]);
    students.insert(String::from("Polska Człowiek"), vec![5, 5, 4]);

    println!("{:?}", students);

    add_score(&mut students, "Aneta Haerka", 5);
    add_score(&mut students, "Anna Wanna", 5);
    add_score(&mut students, "Polska Człowiek", 2);
    add_score(&mut students, "Polska Człowiek", 2);
    add_score(&mut students, "Polska Człowiek", 2);

    println!("{:?}", students);

    println!("Anna Wanna AVG: {:0>1.2}", average(&students["Anna Wanna"]));
    println!("Aneta Haerka AVG: {:0>1.2}", average(&students["Aneta Haerka"]));
    println!("Polska Człowiek AVG: {:0>1.2}", average(&students["Polska Człowiek"]));

    println!("Top student: {:?}", top_student(&students));
}

//src/analyzer.rs

use std::collections::HashMap;
use std::str;



// [x] Subprogram 1: Build the Dictionary ADT
pub fn build_lexicon(csv_data: &str) -> HashMap<String, f64> {
    
    let mut hash_map: HashMap<String, f64> = HashMap::new();

    for line in csv_data.lines() {
        let parts: Vec<&str> = line.split(',').collect();

        if parts.len() >= 2 {
            let word = parts[0].trim().to_lowercase();
            let score_text = parts[1].trim();

            // Exception handling for parsing
            match score_text.parse::<f64>() {
                Ok(score) => {
                    hash_map.insert(word, score);
                }
                Err(_) => {
                    eprintln!("Warning: Could not parse '{}' into a number.", score_text);
                }
            }
        }
    }
    
    println!("Successfully loaded {} words into the dictionary\n", hash_map.len());
    
    // Return the completed dictionary
    hash_map
}  

// [x]Subprogram 2: Analyze the Review File
pub fn analyze_review(review_text: &str, lexicon: &HashMap<String, f64>) -> f64 {
    let mut total_score: f64 = 0.0;
    
    // [x] Print the header ONCE before the loop starts
    println!("[word: current_score, accumulated_score]");

    for word in review_text.split_whitespace() {
        let clean_word = word.to_lowercase();
        let clean_word = clean_word.trim_matches(|c: char| !c.is_alphabetic());

        if let Some(&score) = lexicon.get(clean_word) {
            total_score += score;
            
            // [x] Round the total_score to 2 decimal places to avoid weird floating-point 
            // math errors (like 0.32000000000000006)
            total_score = (total_score * 100.0).round() / 100.0;

            // [x] Print the raw data without brackets to match the image
            println!("{}: {}, {}", clean_word, score, total_score);
        }
    }

    total_score
}

// Subprogram 3: Multi-Way Selection for Star Rating
// [x] Pass the filename into this function for display purposes
pub fn get_star_rating(score: f64, filename: &str) {
    let stars = match score {
        s if s < -5.0 => 1,
        s if s >= -5.0 && s < -1.0 => 2,
        s if s >= -1.0 && s < 1.0 => 3,
        s if s >= 1.0 && s < 5.0 => 4,
        s if s >= 5.0 => 5,
        _ => 0, 
    };
    
    //Display output
    println!("{} Stars: {}", filename, stars);
}
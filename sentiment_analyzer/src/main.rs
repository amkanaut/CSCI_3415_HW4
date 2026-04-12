// src/main.rs

use std::env;
use std::fs;
use std::io::{self, Write};

//  Declare the module. Rust looks for this
mod analyzer; 

fn main() {
    // [x] Collect command line arguments
    let args: Vec<String> = env::args().collect();
    let sentiment_analyzer = &args[0]; 

    // [x] Check that command line argument satisfies usage
    if args.len() == 2 {
        let csv_file = &args[1];
        println!("The file to read is: {}", csv_file);

        //[x] Read CSV file into a STRING
        let sent_table = fs::read_to_string(csv_file)
            .expect("File should have been read");
            
        let lexicon = analyzer::build_lexicon(&sent_table); // Call to subprogram 1 (Build Lexicon)

        // [x]User prompt for csv file

        print!("Enter name of file to review ");
        io::stdout().flush().unwrap();

        let mut review_filename = String::new();
        io::stdin()
            .read_line(&mut review_filename)
            .expect("Failed to read user input");

        let review_filename = review_filename.trim();
        

        // [x] Read the user inputted file
        match fs::read_to_string(review_filename) {
            Ok(review_text) => {
                // Call Subprogram 2
                let final_score = analyzer::analyze_review(&review_text, &lexicon);
                
                // [x]Print the exact score line with a blank line above it
                println!("\n{} score: {}", review_filename, final_score);

                // [x] Call Subprogram 3 (passing the filename in)
                analyzer::get_star_rating(final_score, review_filename);
            }
            Err(_) => {
                eprintln!("Error: Could not locate or read the file '{}'", review_filename);
            }
        }
        
    } else {
        // Command-line exception handling
        println!("Usage: {} <path_to_socialsent.csv>", sentiment_analyzer);
    }
}
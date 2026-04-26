use std::io; // Import standard input/output library

// Define a Movie struct to store all movie attributes
#[derive(Debug, Clone)] // Debug allows printing, Clone allows copying
struct Movie {
    name: String,
    director: String,
    genre: String,
    price: f32,
    rating: f32,
}

fn main() {
    // Create a vector (list) of movies (our dataset)
    let movies = vec![
        Movie { name: "Inception".to_string(), director: "Nolan".to_string(), genre: "Sci-Fi".to_string(), price: 12.0, rating: 8.8 },
        Movie { name: "Titanic".to_string(), director: "Cameron".to_string(), genre: "Romance".to_string(), price: 10.0, rating: 7.8 },
        Movie { name: "Avengers".to_string(), director: "Whedon".to_string(), genre: "Action".to_string(), price: 15.0, rating: 8.0 },
        Movie { name: "Interstellar".to_string(), director: "Nolan".to_string(), genre: "Sci-Fi".to_string(), price: 14.0, rating: 8.6 },
        Movie { name: "The Dark Knight".to_string(), director: "Nolan".to_string(), genre: "Action".to_string(), price: 13.0, rating: 9.0 },
        Movie { name: "Pulp Fiction".to_string(), director: "Tarantino".to_string(), genre: "Crime".to_string(), price: 11.0, rating: 8.9 },
        Movie { name: "The Matrix".to_string(), director: "Wachowski".to_string(), genre: "Sci-Fi".to_string(), price: 12.5, rating: 8.7 },
        Movie { name: "Forrest Gump".to_string(), director: "Zemeckis".to_string(), genre: "Drama".to_string(), price: 10.5, rating: 8.8 },
        Movie { name: "The Shawshank Redemption".to_string(), director: "Darabont".to_string(), genre: "Drama".to_string(), price: 13.5, rating: 9.3 },
        Movie { name: "Gladiator".to_string(), director: "Scott".to_string(), genre: "Action".to_string(), price: 12.0, rating: 8.5 },
        Movie { name: "The Godfather".to_string(), director: "Coppola".to_string(), genre: "Crime".to_string(), price: 14.0, rating: 9.2 },
        Movie { name: "Jurassic Park".to_string(), director: "Spielberg".to_string(), genre: "Adventure".to_string(), price: 11.5, rating: 8.1 },
        Movie { name: "The Lion King".to_string(), director: "Allers".to_string(), genre: "Animation".to_string(), price: 9.5, rating: 8.5 },
        Movie { name: "Fight Club".to_string(), director: "Fincher".to_string(), genre: "Drama".to_string(), price: 10.0, rating: 8.8 },
    ];

    // Infinite loop so program keeps running until manually closed
    loop {
        println!("\nEnter director (or None):");
        let director = read_string(); // Read optional string input

        println!("Enter genre (or None):");
        let genre = read_string(); // Read optional string input

        println!("Enter max price (or None):");
        let price = read_optional_f32(); // Read optional float input

        println!("Enter min rating (or None):");
        let rating = read_optional_f32(); // Read optional float input

        println!("Sort by (name, director, genre, price, rating):");
        let sort_by = read_string(); // Read sorting preference

        // Filter movies based on user input
        let filtered = filter_movies(&movies, director, genre, price, rating);

        // If no movies match, print message and restart loop
        if filtered.is_empty() {
            println!("No matching movies found.");
            continue;
        }

        // Clone filtered results so we can sort them
        let mut results = filtered.clone();

        // Sort movies based on user-selected key
        sort_movies(&mut results, &sort_by);

        println!("\nResults:");

        // Print each movie in the result list
        for m in results {
            println!("{:?}", m); // Debug print format
        }
    }
}

// Function to read a string input and convert to Option<String>
fn read_string() -> Option<String> {
    let mut input = String::new(); // Create empty string buffer
    io::stdin().read_line(&mut input).unwrap(); // Read user input

    let trimmed = input.trim(); // Remove whitespace/newline

    // If user types "None", return None (ignore filter)
    if trimmed.eq_ignore_ascii_case("None") {
        None
    } else {
        Some(trimmed.to_string()) // Otherwise return the string
    }
}

// Function to read a float input and convert to Option<f32>
fn read_optional_f32() -> Option<f32> {
    let mut input = String::new(); // Buffer for input
    io::stdin().read_line(&mut input).unwrap(); // Read input

    let trimmed = input.trim(); // Clean input

    // If user enters "None", ignore this filter
    if trimmed.eq_ignore_ascii_case("None") {
        None
    } else {
        trimmed.parse().ok() // Try to parse number, return None if invalid
    }
}

// Function to filter movies based on optional criteria
fn filter_movies(
    movies: &Vec<Movie>,              // Reference to movie list
    director: Option<String>,         // Optional director filter
    genre: Option<String>,            // Optional genre filter
    max_price: Option<f32>,           // Optional max price
    min_rating: Option<f32>,          // Optional min rating
) -> Vec<Movie> {
    movies
        .iter() // Iterate over movie list
        .filter(|m| { // Apply filtering condition to each movie
            // Check each condition:
            // If filter is None → ignore it
            // Otherwise → enforce condition

            (director.is_none() || m.director == director.clone().unwrap()) &&
            (genre.is_none() || m.genre == genre.clone().unwrap()) &&
            (max_price.is_none() || m.price <= max_price.unwrap()) &&
            (min_rating.is_none() || m.rating >= min_rating.unwrap())
        })
        .cloned() // Convert references into owned Movie objects
        .collect() // Collect into a new vector
}

// Function to sort movies based on user-selected key
fn sort_movies(movies: &mut Vec<Movie>, key: &Option<String>) {
    match key.as_deref() { // Convert Option<String> to Option<&str>
        Some("name") => movies.sort_by(|a, b| a.name.cmp(&b.name)),
        Some("director") => movies.sort_by(|a, b| a.director.cmp(&b.director)),
        Some("genre") => movies.sort_by(|a, b| a.genre.cmp(&b.genre)),
        Some("price") => movies.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap()),
        Some("rating") => movies.sort_by(|a, b| b.rating.partial_cmp(&a.rating).unwrap()), // Descending
        _ => println!("Invalid sort key. No sorting applied."),
    }
}
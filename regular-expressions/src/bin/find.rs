use regex::Regex;

fn main() {
    let re = Regex::new(r"ue").unwrap();
    let text = "my movie 🔥 queue";

    match re.find(text) {
        Some(data) => {
            println!("{} {} {}", data.start(), data.end(), data.as_str());
        }
        None => println!("No matches found"),
    }

    //or

    for data in re.find_iter(text) {
        println!("{} {} {}", data.start(), data.end(), data.as_str());
    }

    // let re2 = Regex::new(r"\d+").unwrap();
    // or
    let re2 = Regex::new("\\d+").unwrap();

    let text2 = "My zip code is 90210. I am very rych.";

    for data in re2.find_iter(text2) {
        println!("{} {} {}", data.start(), data.end(), data.as_str());
    }

    let re3 = Regex::new("\\D+").unwrap();

    for data in re3.find_iter(text2) {
        println!("{} {} {}", data.start(), data.end(), data.as_str());
    }
}

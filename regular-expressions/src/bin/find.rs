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
    // let re2 = Regex::new("\\d+").unwrap();

    let text2 = "My zip code is 90210. I am very rych.";

    let regexV = vec![
        Regex::new("\\d+").unwrap(),
        Regex::new("\\D+").unwrap(),
        Regex::new("\\W").unwrap(),
        Regex::new("\\s").unwrap(),
        Regex::new("\\b[ir]\\w+").unwrap(),
        Regex::new("\\d{1,3}").unwrap(),
        Regex::new("\\d{3,}").unwrap(),
    ];

    for regex in regexV {
        for data in regex.find_iter(text2) {
            println!("{:?} {:?}", regex, data);
        }
    }

    let text3 = "Hey, this is Bob. Your program sucks. I can be reached at 555-123-4567 and I`d appreciate a call tomorrow";
    let regexV2 = vec![
        Regex::new("\\d{3}-\\d{3}-\\d{4}").unwrap(),
        Regex::new("[\\d-]+").unwrap(),
    ];

    for regex in regexV2 {
        for data in regex.find_iter(text3) {
            println!("{:?} {:?}", regex, data);
        }
    }
}

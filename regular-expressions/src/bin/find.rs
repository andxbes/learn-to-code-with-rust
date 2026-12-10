use regex::Regex;

fn print_result(regexes: Vec<Regex>, text: &str) {
    println!("\r\n{}", text);
    for regex in regexes {
        for data in regex.find_iter(text) {
            println!("{:?} {:?}", regex, data);
        }
    }
}

fn regex_variants() {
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

    // or

    let captures = re.captures(text).unwrap();
    println!("{}", &captures[0]);
    println!("{}", &captures[0]);

    // let re2 = Regex::new(r"\d+").unwrap();
    // or
    // let re2 = Regex::new("\\d+").unwrap();
}

fn main() {
    regex_variants();

    let text2 = "My zip code is 90210. I am very rych.";
    let regex_v = vec![
        Regex::new("\\d+").unwrap(),
        Regex::new("\\D+").unwrap(),
        Regex::new("\\W").unwrap(),
        Regex::new("\\s").unwrap(),
        Regex::new("\\b[ir]\\w+").unwrap(),
        Regex::new("\\d{1,3}").unwrap(),
        Regex::new("\\d{3,}").unwrap(),
    ];
    print_result(regex_v, text2);

    let text3 = "Hey, this is Bob. Your program sucks. I can be reached at 555-123-4567 and I`d appreciate a call tomorrow";
    let regex_v2 = vec![
        Regex::new("\\d{3}-\\d{3}-\\d{4}").unwrap(),
        Regex::new("[\\d-]+").unwrap(),
    ];
    print_result(regex_v2, text3);

    let text4 = "Hey, this is Bob. Your program sucks. I can be reached at 555 123  4567 or 555-123-4567 and I`d appreciate a call tomorrow ";
    let regex_v3 = vec![
        Regex::new("\\d{3}\\s+\\d{3}\\s+\\d{4}").unwrap(),
        Regex::new("(\\d+(\\s+|-))+").unwrap(),
    ];
    print_result(regex_v3, text4);

    let text5 = "123 Elm Street, Palm Springs, CA";
    let regex_v5 = vec![
        Regex::new(r"(\d+)(.+)(\w{2})").unwrap(),
        Regex::new(r"(?<number>\d+)(.+)(\w{2})").unwrap(),
    ];
    print_result(regex_v5, text5);
}

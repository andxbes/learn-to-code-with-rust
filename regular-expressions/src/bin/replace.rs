use regex::Regex;

fn main() {
    let re = Regex::new(r"(?<count>\d+)").unwrap();
    let text = "I have 2 apples and 10 bananas";
    let result = re.replace_all(text, "##some number $count##");

    println!("{:#?}", result);
}

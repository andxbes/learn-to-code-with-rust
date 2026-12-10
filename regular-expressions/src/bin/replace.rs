use regex::Regex;

fn main() {
    let re = Regex::new(r"(?<count>\d+)").unwrap();
    let text = "I have 2 apples and 10 bananas";
    let result = re.replace_all(text, "##some number $count##");

    println!("{:#?}", result);

    let re2: Regex = Regex::new(r"(?<count>\d+)\s(?<fruit>\w+)").unwrap();
    let result = re2.replace_all(text, "$fruit ($count)");

    println!("{:#?}", result);
}

fn next_language<'a>(languages: &'a [String], current: &str) -> &'a str {
    let mut found = false;

    for lang in languages {
        if found {
            return lang;
        }

        if lang == current {
            found = true;
        }
    }

    languages.last().unwrap()
}

fn last_language<'a>(languages: &'a [String]) -> &'a str {
    languages.last().unwrap()
}

fn longest_languange<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

fn main() {
    let languages = vec![
        String::from("rust"),
        String::from("go"),
        String::from("typescript"),
    ];

    let mut result = next_language(&languages, "rust");
    println!("{}", result);
    result = last_language(&languages);
    println!("{}", result);
    result = longest_languange(&languages[0], &languages[1]);
    println!("{}", result);
}

use std::vec;

fn print_elements(v: &[String]) {
    /*
    for el in v {
        print!("{}, ", el);
    }

    print!("\n");
    */
    v
        .iter()
        .map(|el| format!("{} {}", el, el))
        .for_each(|el| print!("{}, ", el));
}

fn shorten_strings(v: &mut [String]) {
       v
           .iter_mut()
           .for_each(|el| el.truncate(1));
}

fn to_uppercase(v: &[String]) -> Vec<String> {
    v
        .iter()
        .map(|el| el.to_uppercase())
        .collect()
}

fn move_elements(vec_a: Vec<String>, vec_b: &mut Vec<String>) {
    vec_a.into_iter().for_each(|el| vec_b.push(el));
}

fn explode(vec: &[String]) -> Vec<Vec<String>> {
   vec
       .iter()
       .map(|el| el.chars().map(|c| c.to_string()).collect())
       .collect()
}

fn find_color_or(colors: &[String], search: &str, fallback: &str) -> String {
    colors.iter().find(|el| el.contains(search))
        .map_or(
            String::from(fallback), |el| el.to_string()
        )
}

fn main() {
    let mut colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue"),
    ];

    //print_elements(&colors);
    //shorten_strings(&mut colors);
    //println!("{:#?}", colors);
    
    //let uppercased = to_uppercase(&colors);
    //println!("{:#?}", uppercased);

    //let mut destination = vec![];
    //move_elements(colors, &mut destination);
    //println!("Destination: {:#?}", destination);
    
    //let exploded = explode(&colors);
    //println!("exploded: {:#?}", exploded);
    
    let found_color = find_color_or(&colors, "re", "NONE");
    println!("{}", found_color);
}

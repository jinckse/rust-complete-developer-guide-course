use std::{fs, io::Error, string};

fn extract_errors(text: &str) -> Vec<&str> {
   let split_text = text.split("\n");
   let mut results = vec![];


   for line in split_text {
       if line.starts_with("ERROR") {
           results.push(line);
       }
   }

   results
}

fn main() -> Result<(), Error> {
    let text = fs::read_to_string("logs.txt")?;
    let error_logs = extract_errors(text.as_str());

    fs::write("i/errors.txt", error_logs.join("\n"))?;

    Ok(())

    /*
    let text = fs::read_to_string("logs.txt")
        .expect("Failed to read logs as text");

    let error_logs = extract_errors(text.as_str());

    fs::write("errors.txt", error_logs.join("\n"))
        .expect("Failed to write errors.txt");

    match fs::read_to_string("logs.txt") {
        Ok(text_read_from_file) => {
            let error_logs = extract_errors(text_read_from_file.as_str());
            match fs::write("errors.txt", error_logs.join("\n")) {
                Ok(..) => println!("Wrote errors.txt"),
                Err(reason_write_failed) => {
                    println!("Writing errors.txt failed: {}", reason_write_failed)
                }
            }
        }
        Err(why_this_failed) => {
            println!("Failed to read file: {}", why_this_failed);
        }
    }
    */



    /*
    match divide(5.0, 3.0) {
        Ok(result_of_division) => {
            println!("{}", result_of_division);
        }
        Err(what_went_wrong) => {
            println!("{}", what_went_wrong);
        }
    }

    match validate_email(String::from("asdf@asdf.com")) {
        Ok(..) => println!("Email is valid"),
        Err(reason_this_failed_validation) => {
            println!("{}", reason_this_failed_validation)
        }
    }
    */
}

fn validate_email(email: String) -> Result<(), Error> {
    if email.contains('@') {
        // Success
        Ok(())
    } else {
        Err(Error::other("emails must have an @"))
    }
}

fn divide(a: f64, b: f64) -> Result<f64, Error> {
    if b == 0.0 {
        Err(Error::other("Cannot divide by 0"))
    } else {
        Ok(a / b)
    }
}

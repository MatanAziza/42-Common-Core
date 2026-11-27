use std::io::{Write, stdin, stdout};

pub fn user_input(string: &mut String) {
    let _ = stdout().flush();
    string.clear();
    stdin()
        .read_line(string)
        .expect("Did not enter a correct string");
    string.pop();
}

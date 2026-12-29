use std::{
    fs::File,
    io::{self, ErrorKind, Read},
};

fn main() {
    // let f = File::open("hello.txt");
    // let _f = match f {
    //     Ok(f) => f,
    //     Err(error) => match error.kind() {
    //         ErrorKind::NotFound => match File::create("hello.txt") {
    //             Ok(fc) => fc,
    //             Err(error) => panic!("Error creating file: {error}"),
    //         },
    //         _ => panic!("Problem opening file: {error:?}"),
    //     },
    // };

    let _f = File::open("hello.txt").unwrap_or_else(|error| match error.kind() {
        ErrorKind::NotFound => {
            File::create("hello.txt").unwrap_or_else(|error| panic!("Error creating file: {error}"))
        }
        _ => panic!("Error reasing file: {error}"),
    });

    let _username = read_username_from_file().unwrap();
}

fn read_username_from_file() -> Result<String, io::Error> {
    // let username_file_result = File::open("hello.txt");
    //
    // let mut username_file = match username_file_result {
    //     Ok(f) => f,
    //     Err(error) => return Err(error),
    // };
    //
    // let mut username = String::new();
    //
    // match username_file.read_to_string(&mut username) {
    //     Ok(_) => Ok(username),
    //     Err(e) => Err(e),
    // }

    let mut username_file = File::open("hello.txt")?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}

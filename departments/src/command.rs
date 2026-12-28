use std::str::FromStr;

pub enum Command {
    Add {
        department: String,
        employee: String,
    },
    List {
        department: String,
    },
    ListAll,
    Quit,
}

#[derive(Debug)]
pub struct CommandParseErr;

impl FromStr for Command {
    type Err = CommandParseErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_whitespace().collect::<Vec<&str>>().as_slice() {
            ["add", employee, "to", department] => Ok(Command::Add {
                department: department.to_string(),
                employee: employee.to_string(),
            }),
            ["list", department] => Ok(Command::List {
                department: department.to_string(),
            }),
            ["list-all"] => Ok(Command::ListAll),
            ["quit"] | ["q"] => Ok(Command::Quit),
            _ => Err(CommandParseErr),
        }
    }
}

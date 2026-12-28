use std::{io, process::exit};

use crate::{command::Command, department::Company};

mod command;
mod department;

fn execute_command(company: &mut Company, cmd: &Command) {
    match cmd {
        Command::Add {
            department,
            employee,
        } => {
            company.add_employee_to_department(&employee, &department);
        }
        Command::List { department } => {
            let employees = company.list_employees_for_department(&department);
            for employee in &employees {
                println!("Employee: {employee}")
            }
        }
        Command::ListAll => {
            let employees_grouped = company.list_all_employees();
            for (department, employees) in &employees_grouped {
                println!("Dep: {department}");
                for employee in employees {
                    println!(" - {employee}");
                }
            }
        }
        Command::Quit => exit(0),
    }
}

fn command_line(company: &mut Company) {
    let stdin = io::stdin();
    let mut line = String::new();
    loop {
        let _ = stdin.read_line(&mut line);
        let text = line.trim();
        let cmd: Command = text.parse().expect("Error parsing command!");
        execute_command(company, &cmd);
        line.clear()
    }
}

fn main() {
    let mut company = Company::default();
    command_line(&mut company)
}

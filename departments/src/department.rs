use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Company {
    departments: BTreeMap<String, BTreeSet<String>>,
}

impl Company {
    pub fn add_employee_to_department(&mut self, employee: &str, department: &str) {
        let department_str = String::from(department);
        self.departments
            .entry(department_str)
            .and_modify(|employees| {
                employees.insert(employee.to_string());
            })
            .or_insert(BTreeSet::from([employee.to_string()]));
    }

    pub fn list_employees_for_department(&self, department: &str) -> BTreeSet<String> {
        self.departments
            .get(department)
            .cloned()
            .unwrap_or_default()
    }

    pub fn list_all_employees(&self) -> Vec<(&String, Vec<&String>)> {
        self.departments
            .iter()
            .map(|(key, value)| (key, value.iter().collect()))
            .collect()
    }
}

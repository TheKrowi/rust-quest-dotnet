// iterators1 · LINQ, translated (reference solution)

pub struct Employee {
    pub name: String,
    pub department: String,
    pub salary: u32,
    pub active: bool,
}

pub fn active_names(employees: &[Employee]) -> Vec<String> {
    employees
        .iter()
        .filter(|e| e.active)
        .map(|e| e.name.clone())
        .collect()
}

pub fn payroll(employees: &[Employee], dept: &str) -> u32 {
    employees
        .iter()
        .filter(|e| e.department == dept)
        .map(|e| e.salary)
        .sum()
}

pub fn anyone_above(employees: &[Employee], threshold: u32) -> bool {
    employees.iter().any(|e| e.salary > threshold)
}

pub fn top_earners(employees: &[Employee], n: usize) -> Vec<&str> {
    let mut sorted: Vec<&Employee> = employees.iter().collect();
    sorted.sort_by(|a, b| b.salary.cmp(&a.salary));
    sorted.into_iter().take(n).map(|e| e.name.as_str()).collect()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn employee(name: &str, department: &str, salary: u32, active: bool) -> Employee {
        Employee {
            name: name.to_string(),
            department: department.to_string(),
            salary,
            active,
        }
    }

    fn staff() -> Vec<Employee> {
        vec![
            employee("Ada", "Engineering", 120, true),
            employee("Linus", "Engineering", 110, false),
            employee("Grace", "Research", 130, true),
            employee("Ken", "Research", 90, true),
            employee("Barbara", "Sales", 80, true),
        ]
    }

    #[test]
    fn filters_and_maps() {
        assert_eq!(active_names(&staff()), vec!["Ada", "Grace", "Ken", "Barbara"]);
    }

    #[test]
    fn sums() {
        let staff = staff();
        assert_eq!(payroll(&staff, "Engineering"), 230);
        assert_eq!(payroll(&staff, "Marketing"), 0);
    }

    #[test]
    fn any() {
        let staff = staff();
        assert!(anyone_above(&staff, 125));
        assert!(!anyone_above(&staff, 130));
    }

    #[test]
    fn orders_and_takes() {
        let staff = staff();
        assert_eq!(top_earners(&staff, 2), vec!["Grace", "Ada"]);
        assert_eq!(top_earners(&staff, 10).len(), 5);
    }
}

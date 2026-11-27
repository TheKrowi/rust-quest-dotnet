// iterators1 · LINQ, translated
//
// 🟦 C#    employees.Where(e => e.Active).Select(e => e.Name).ToList()
// 🦀 Rust  employees.iter().filter(|e| e.active).map(|e| e.name.clone()).collect()
//
// The cheat sheet:
//   Where       -> filter          Select      -> map
//   SelectMany  -> flat_map        Sum / Count -> sum / count
//   Any / All   -> any / all       First(OrDefault) -> next / find
//   Take / Skip -> take / skip     Aggregate   -> fold
//   ToList      -> collect::<Vec<_>>()   ToDictionary -> collect::<HashMap<_, _>>()
//   OrderBy     -> no lazy version: collect into a Vec, then sort_by / sort_by_key
//
// `.iter()` yields references (&Employee). That's why you `.clone()` a name to
// get an owned String, or keep `&str`s that borrow from the employees.
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

pub struct Employee {
    pub name: String,
    pub department: String,
    pub salary: u32,
    pub active: bool,
}

/// C#: employees.Where(e => e.Active).Select(e => e.Name).ToList()
pub fn active_names(employees: &[Employee]) -> Vec<String> {
    todo!()
}

/// Total salary of everyone (active or not) in the department.
/// C#: employees.Where(e => e.Department == dept).Sum(e => e.Salary)
pub fn payroll(employees: &[Employee], dept: &str) -> u32 {
    todo!()
}

/// C#: employees.Any(e => e.Salary > threshold)
pub fn anyone_above(employees: &[Employee], threshold: u32) -> bool {
    todo!()
}

/// Names of the `n` best-paid employees, best-paid first.
/// C#: employees.OrderByDescending(e => e.Salary).Take(n).Select(e => e.Name)
pub fn top_earners(employees: &[Employee], n: usize) -> Vec<&str> {
    todo!()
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

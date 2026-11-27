// collections1 · Vec and slices (reference solution)

pub fn clean_readings(readings: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for &reading in readings {
        if reading >= 0 {
            result.push(reading);
        }
    }
    result.sort();
    result.dedup();
    result
}

pub fn top_n(readings: &mut [i32], n: usize) -> &[i32] {
    readings.sort_by(|a, b| b.cmp(a));
    let end = n.min(readings.len());
    &readings[..end]
}

pub fn insert_sorted(sorted: &mut Vec<i32>, value: i32) {
    let position = sorted.binary_search(&value).unwrap_or_else(|pos| pos);
    sorted.insert(position, value);
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_readings() {
        assert_eq!(clean_readings(&[5, -1, 3, 5, 0, -7, 3]), vec![0, 3, 5]);
        assert_eq!(clean_readings(&[]), Vec::<i32>::new());
    }

    #[test]
    fn takes_the_top() {
        let mut readings = vec![5, 1, 9, 3];
        assert_eq!(top_n(&mut readings, 2), &[9, 5]);
        assert_eq!(top_n(&mut readings, 10), &[9, 5, 3, 1]);
    }

    #[test]
    fn inserts_in_order() {
        let mut sorted = vec![1, 3, 5];
        insert_sorted(&mut sorted, 4);
        insert_sorted(&mut sorted, 0);
        insert_sorted(&mut sorted, 9);
        insert_sorted(&mut sorted, 3);
        assert_eq!(sorted, vec![0, 1, 3, 3, 4, 5, 9]);
    }
}

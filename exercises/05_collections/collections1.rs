// collections1 · Vec and slices
//
// 🟦 C#    List<int>          var list = new List<int> { 3, 1 }; list.Add(2); list.Sort();
//          Span<int>          a view into part of an array, no copying
// 🦀 Rust  Vec<i32>           let mut v = vec![3, 1]; v.push(2); v.sort();
//          &[i32] / &mut [i32]  a "slice": a borrowed view into (part of) a Vec or array
//
// Take `&[T]` as a parameter when you only need to read a list: callers can then
// pass a Vec, an array or a sub-range. Take `&mut Vec<T>` only when you need to
// grow or shrink it.
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// A new Vec without negative readings, sorted ascending, without duplicates.
/// C#: readings.Where(r => r >= 0).Distinct().OrderBy(r => r).ToList()
/// (Do it with a loop and Vec methods. Iterators get their own chapter.)
pub fn clean_readings(readings: &[i32]) -> Vec<i32> {
    todo!()
}

/// Sorts the readings in place, highest first, and returns a view of the top `n`.
/// If there are fewer than `n` readings, return all of them.
pub fn top_n(readings: &mut [i32], n: usize) -> &[i32] {
    todo!()
}

/// Inserts `value` into an already-sorted Vec so that it stays sorted.
/// C#: var i = list.BinarySearch(value); list.Insert(i < 0 ? ~i : i, value);
pub fn insert_sorted(sorted: &mut Vec<i32>, value: i32) {
    todo!()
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

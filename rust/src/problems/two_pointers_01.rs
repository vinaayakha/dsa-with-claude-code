// Problem: Two Sum II - Sorted Array
// Difficulty: Easy | Topic: Two Pointers
//
// Given a 1-indexed sorted array, find two numbers that add up to target.
// Return their indices (1-indexed).
//
// Key insight: Since array is sorted, use two pointers from both ends!
//
// ============ LANGUAGE BRIDGE (for JS/Python/Go devs) ============
//
// | JS/Python              | Rust equivalent                      |
// |------------------------|--------------------------------------|
// | let l=0, r=arr.length-1| let (mut l, mut r) = (0, nums.len()-1)|
// | while (l < r)          | while l < r                          |
// | arr[l], arr[r]         | nums[l], nums[r]                     |
// | return [l+1, r+1]      | vec![l as i32 + 1, r as i32 + 1]     |
//
// RUST GOTCHAS:
// - nums.len() returns usize, not i32. Cast with `as i32` for return
// - Use saturating_sub(1) to avoid underflow: nums.len().saturating_sub(1)
// - &[i32] is a slice (borrowed), like a Go slice - no ownership transfer
// - Vec<i32> is owned, like make([]int) in Go - you're returning new memory

pub fn two_sum(numbers: &[i32], target: i32) -> Vec<i32> {
    // todo!("Implement using two pointers technique")
    let mut l = 0;
    let mut r = numbers.len() - 1;

    while l < r {
        let sum = numbers[l] + numbers[r];

        if sum == target {
            return vec![(l + 1) as i32, (r + 1) as i32];
        } else if sum < target {
            l += 1;
        } else {
            r -= 1;
        }
    }

    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_case() {
        // 2 + 7 = 9
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), vec![1, 2]);
    }

    #[test]
    fn test_not_adjacent() {
        // 2 + 4 = 6 (indices 1 and 3, not adjacent)
        assert_eq!(two_sum(&[2, 3, 4], 6), vec![1, 3]);
    }

    #[test]
    fn test_negative_numbers() {
        // -1 + 0 = -1
        assert_eq!(two_sum(&[-1, 0], -1), vec![1, 2]);
    }

    #[test]
    fn test_negative_target() {
        // -3 + 1 = -2
        assert_eq!(two_sum(&[-3, -1, 0, 1, 2], -2), vec![1, 4]);
    }

    #[test]
    fn test_zero_target() {
        // -2 + 2 = 0
        assert_eq!(two_sum(&[-2, -1, 0, 1, 2], 0), vec![1, 5]);
    }

    #[test]
    fn test_duplicates_in_array() {
        // 3 + 3 = 6 (only valid pair: 1+7=8, 1+3=4, 3+3=6 ✓)
        assert_eq!(two_sum(&[1, 3, 3, 7], 6), vec![2, 3]);
    }

    #[test]
    fn test_large_numbers() {
        // 500 + 500 = 1000
        assert_eq!(two_sum(&[-500, 0, 500, 500], 1000), vec![3, 4]);
    }

    #[test]
    fn test_minimum_length() {
        // Smallest valid input: 2 elements
        assert_eq!(two_sum(&[1, 2], 3), vec![1, 2]);
    }
}

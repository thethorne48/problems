use std::collections::HashMap;

#[allow(dead_code)]
struct Solution {}

impl Solution {
    #[allow(dead_code)]
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut dict = HashMap::new();
        for (i, num) in nums.iter().enumerate() {
            let factor = target - num;
            if let Some(index) = dict.get(&factor) {
                return [*index, i as i32].to_vec();
            } else {
                dict.insert(*num, i as i32);
                continue;
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::Solution;

    #[test]
    fn test_two_sum() {
        let result = Solution::two_sum([2, 7, 11, 15].to_vec(), 9);
        assert_eq!(result, [0, 1].to_vec());
        let result = Solution::two_sum([3, 2, 4].to_vec(), 6);
        assert_eq!(result, [1, 2].to_vec());
        let result = Solution::two_sum([3, 3].to_vec(), 6);
        assert_eq!(result, [0, 1].to_vec());
    }
}

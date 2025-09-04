struct Solution;

impl Solution {
    pub fn find_closest(x: i32, y: i32, z: i32) -> i32 {
        let (a, b) = ((z - x).abs(), (z - y).abs());
        if a == b {
            0
        } else if a < b {
            1
        } else {
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Solution;

    #[test]
    fn case_1() {
        let result = Solution::find_closest(2, 7, 4);
        assert_eq!(result, 1);
    }

    #[test]
    fn case_2() {
        let result = Solution::find_closest(2, 5, 6);
        assert_eq!(result, 2);
    }

    #[test]
    fn case_3() {
        let result = Solution::find_closest(1, 5, 3);
        assert_eq!(result, 0);
    }
}

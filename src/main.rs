use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn find_target_sum_ways(nums: Vec<i32>, target: i32) -> i32 {
        let mut dp: HashMap<i32, i32> = HashMap::new();
        dp.insert(0, 1);
        for num in nums {
            let mut temp: HashMap<i32, i32> = HashMap::new();
            for (key, val) in &dp {
                *temp.entry(key + num).or_insert(0) += val;
                *temp.entry(key - num).or_insert(0) += val;
            }
            dp = temp;
        }
        *dp.get(&target).unwrap_or(&0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_case_1() {
        let nums = vec![1, 1, 1, 1, 1];
        let target = 3;
        assert_eq!(Solution::find_target_sum_ways(nums, target), 5);
    }

    #[test]
    fn test_case_2() {
        let nums = vec![1];
        let target = 1;
        assert_eq!(Solution::find_target_sum_ways(nums, target), 1);
    }

    #[test]
    fn test_case_3() {
        let nums = vec![1, 2, 3];
        let target = 4;
        assert_eq!(Solution::find_target_sum_ways(nums, target), 1);
    }

    #[test]
    fn test_case_4() {
        let nums = vec![0, 0, 0, 0, 0];
        let target = 0;
        assert_eq!(Solution::find_target_sum_ways(nums, target), 32);
    }

    #[test]
    fn test_case_5() {
        let nums = vec![2, 2, 1];
        let target = 3;
        assert_eq!(Solution::find_target_sum_ways(nums, target), 1);
    }
}

fn main() {
    println!("Hello World!");
}

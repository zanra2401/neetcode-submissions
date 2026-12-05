impl Solution {
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        let mut left: usize = 0;
        let mut right: usize = numbers.len() - 1;
        let mut res: Vec<i32> = vec![0; 2];
        while left < right {
            let sum: i32 = numbers[left] + numbers[right];
            if target > sum {
                left += 1;
            } else if target < sum {
                right -= 1;
            } else {
                res[0] = left as i32 + 1;
                res[1] = right as i32 + 1;
                break;
            }
        }
        return res;
    }
}

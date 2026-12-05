impl Solution {
    pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        Self::bubble_sort(&mut nums);
        
        let mut left: usize = 0;
        let mut anchor: usize = 0;
        let mut right: usize = nums.len() - 1;
        let mut ans: HashSet<Vec<i32>> = HashSet::new();
        while anchor + 1 < right {
            let sum: i32 = nums[anchor] + nums[left] + nums[right];
            if left >= right {
                anchor += 1;
                left = anchor + 1;
                right = nums.len() - 1;
            } else if sum < 0 {
                left += 1;
            } else if sum > 0 {
                right -= 1;
            } else {
                if !ans.contains(&vec![nums[anchor], nums[left], nums[right]]) {
                    ans.insert(vec![nums[anchor], nums[left], nums[right]]);
                }
                left += 1;
                right -= 1;
            }
        }
    
        return ans.into_iter().collect();
    }

    pub fn bubble_sort(nums: &mut Vec<i32>) {
        for i in 0..nums.len() - 1 {
            for y in 0..nums.len() - 1 - i {
                if nums[y] > nums[y + 1] {
                    nums.swap(y, y + 1);
                }
            }
        }
    }
}

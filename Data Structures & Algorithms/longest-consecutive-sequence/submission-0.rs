impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let hashnum: HashSet<i32> = nums.into_iter().collect();
        let mut valid_start: HashSet<i32> = HashSet::new();

        for num in &hashnum {
            if !hashnum.contains(&(*num - 1)) {
                valid_start.insert(*num);
            }
        }

        let mut max_count: i32 = 0;

        for start in valid_start {
            let mut count: i32 = 1;

            while hashnum.contains(&(start + count)) {
                count += 1;
            }

            if count > max_count {
                max_count = count;
            }
        }

        return max_count;
    }
}

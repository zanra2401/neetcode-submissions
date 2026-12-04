
impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut seen: HashMap<i32, i32> = HashMap::with_capacity(nums.len());

        for (n, &val) in nums.iter().enumerate() {
            let complement = target - val;

            if let Some(&prev_idx) = seen.get(&complement) {
                return vec![prev_idx, n as i32];
            }

            seen.insert(val, n as i32);
        }

        vec![]
    }
}
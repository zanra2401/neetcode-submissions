impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let n = nums.len();
        let mut freq_map: HashMap<i32, usize> = HashMap::new();

        for num in nums {
            *freq_map.entry(num).or_insert(0) += 1;
        }

        let mut buckets: Vec<Vec<i32>> = vec![Vec::new(); n + 1];
        for (num, freq) in freq_map {
            buckets[freq].push(num);
        }

        let target = k as usize;
        let mut res = Vec::with_capacity(target);

        for freq in (1..=n).rev() {
            for &num in &buckets[freq] {
                res.push(num);
                if res.len() == target {
                    return res;
                }
            }
        }

        res
    }
}
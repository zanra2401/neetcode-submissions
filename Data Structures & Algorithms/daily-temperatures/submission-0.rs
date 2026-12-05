impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut ans: Vec<i32> = vec![0; temperatures.len()];
        let mut stack: Vec<usize> = Vec::new();

        for idx in 0..temperatures.len() {
            while let Some(&top_idx) = stack.last() {
                if temperatures[idx] > temperatures[top_idx] {
                    ans[top_idx] = (idx - top_idx) as i32;
                    stack.pop();
                } else {
                    break;
                }
            }

            stack.push(idx);
        }
        return ans;
    }


}

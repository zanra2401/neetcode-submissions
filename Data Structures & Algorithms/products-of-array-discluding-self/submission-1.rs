impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut all_prod: i32 = 0;
        let mut zeros: i32 = 0;

        for num in &nums {
            if *num == 0 {
                zeros += 1;
                continue;
            }
            
            if all_prod == 0 {
                all_prod += *num;
                continue;
            }


            all_prod *= *num;
        }

        let mut res: Vec<i32> = Vec::new();
        println!("{zeros}");
        for num in &nums {
            if zeros > 1 {
                res.push(0);
                continue;
            }
            if zeros > 0 && *num == 0 {
                res.push(all_prod);
                continue;
            } else if zeros > 0 && *num != 0 {
                res.push(0);
                continue;
            }
            res.push(all_prod / *num);
        }

        return res;
    }
}

impl Solution {
    pub fn is_palindrome(mut s: String) -> bool {
        s = s.to_lowercase();
        let mut chars_s: Vec<char> = Vec::new();
        for s1 in s.chars() {
            if s1.is_alphanumeric() {
                chars_s.push(s1);
            }
        }
        let mut left: i32 = 0;
        let mut right: i32 = chars_s.len() as i32 - 1;

        while left < right {
            if chars_s[left as usize] != chars_s[right as usize] {
                return false;
            }
            left += 1;
            right -= 1;
        }

        return true;
    }
}

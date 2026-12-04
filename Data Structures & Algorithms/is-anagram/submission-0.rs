impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.chars().count() != t.chars().count() {
            return false;
        }

        let mut ls: HashMap<char, i32> = HashMap::new();
        let mut rs: HashMap<char, i32> = HashMap::new();

        for ch in s.chars() {
            *ls.entry(ch).or_insert(0) += 1;
        }

        for ch in t.chars() {
            *rs.entry(ch).or_insert(0) += 1;
        }

        ls == rs
    }
}
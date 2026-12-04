impl Solution {
    pub fn is_valid(s: String) -> bool {
        let opening_bracket: HashSet<char> = HashSet::from(['(', '{', '[']);
        let hashmap_bracket: HashMap<char, char> = HashMap::from([('[', ']'), ('{', '}'), ('(', ')')]);
        let mut bracket_stack: Vec<char> = Vec::new();
        for c in s.chars() {
            if opening_bracket.contains(&c) {
                bracket_stack.push(c);
                continue;
            }
            
            if bracket_stack.is_empty() {
                return false;
            }

            let last_char: char = bracket_stack.pop().unwrap();



            if *hashmap_bracket.get(&last_char).unwrap() != c {
                return false;
            }
        }

        if !bracket_stack.is_empty() {
            return false;
        }
        return true;
    }
}

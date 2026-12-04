impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut map: HashMap<[u8; 26], Vec<String>> = HashMap::new();

        for word in strs {
            let mut freq = [0u8; 26];
            for b in word.bytes() {
                let idx = (b - b'a') as usize;
                freq[idx] += 1;
            }

            map.entry(freq).or_default().push(word);
        }

        let mut res: Vec<Vec<String>> = Vec::new();
        for (_, group) in map {
            res.push(group);
        }

        res.sort_by_key(|group| group.len());

        return res;
    }
}
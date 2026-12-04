class Solution:
    def isValid(self, s: str) -> bool:
        opening_bracket: set[str] = {'(', '{', '['}
        hashmap_bracket: dict[str, str] = {'[': ']', '{': '}', '(': ')'}
        bracket_stack: list[str] = []

        for c in s:
            if c in opening_bracket:
                bracket_stack.append(c)
                continue

            if not bracket_stack:
                return False

            last_char: str = bracket_stack.pop()

            if hashmap_bracket[last_char] != c:
                return False

        if bracket_stack:
            return False

        return True
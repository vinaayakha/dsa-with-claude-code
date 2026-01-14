// Problem: Valid Palindrome
// Difficulty: Easy | Topic: Two Pointers
//
// Return true if string is a palindrome (ignoring non-alphanumeric, case-insensitive)
//
// Key insight: Two pointers from both ends, skip non-alphanumeric chars
//
// ============ LANGUAGE BRIDGE (for JS/Python/Go devs) ============
//
// | JS/Python                  | Rust equivalent                       |
// |----------------------------|---------------------------------------|
// | s.length                   | s.len() (bytes) or s.chars().count() |
// | s[i]                       | s.chars().nth(i) - returns Option!   |
// | char.toLowerCase()         | c.to_ascii_lowercase()               |
// | /[a-zA-Z0-9]/.test(c)      | c.is_alphanumeric()                  |
// | s.split('').reverse()      | s.chars().rev()                      |
//
// RUST GOTCHAS:
// - Strings are UTF-8! s[i] doesn't work directly (chars can be multi-byte)
// - Use .chars() iterator or .as_bytes() for ASCII-only strings
// - .as_bytes() returns &[u8], indexable but you're working with bytes
// - For this problem, ASCII is safe since input is "printable ASCII"

pub fn is_palindrome(s: &str) -> bool {
    // todo!("Implement using two pointers - skip non-alphanumeric, ignore case")
    let chars: Vec<char> = s.chars().collect();

    if chars.is_empty() {
        return true;
    }
    let mut l = 0;
    let mut r = s.len() - 1;

    while l < r {
        while l < r && !chars[l].is_alphanumeric() {
            l += 1;
        }

        while l < r && !chars[r].is_alphanumeric() {
            r -= 1;
        }
        if chars[l].to_ascii_lowercase() != chars[r].to_ascii_lowercase() {
            return false;
        }
        l += 1;
        r -= 1;
    }

    return true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_palindrome() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
    }

    #[test]
    fn test_not_palindrome() {
        assert!(!is_palindrome("race a car"));
    }

    #[test]
    fn test_empty_after_cleaning() {
        // Only spaces/punctuation = empty = palindrome
        assert!(is_palindrome(" "));
    }

    #[test]
    fn test_single_char() {
        assert!(is_palindrome("a"));
    }

    #[test]
    fn test_two_same_chars() {
        assert!(is_palindrome("aa"));
    }

    #[test]
    fn test_two_different_chars() {
        assert!(!is_palindrome("ab"));
    }

    #[test]
    fn test_mixed_case() {
        assert!(is_palindrome("Aa"));
    }

    #[test]
    fn test_numbers_only() {
        assert!(is_palindrome("12321"));
    }

    #[test]
    fn test_numbers_not_palindrome() {
        assert!(!is_palindrome("12345"));
    }

    #[test]
    fn test_alphanumeric_mix() {
        // "a1b2b1a" after cleaning
        assert!(is_palindrome("a1b2b1a"));
    }
}

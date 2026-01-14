// Problem: Valid Palindrome
// Difficulty: Easy | Topic: Two Pointers
//
// Return 1 if string is a palindrome (ignoring non-alphanumeric, case-insensitive)
//
// Key insight: Two pointers from both ends, skip non-alphanumeric chars
//
// ============ LANGUAGE BRIDGE (for JS/Python/Go devs) ============
//
// | JS/Python                  | C equivalent                          |
// |----------------------------|---------------------------------------|
// | s.length                   | strlen(s) - but O(n)! Cache it        |
// | s[i]                       | s[i] - direct char access             |
// | char.toLowerCase()         | tolower(c) from <ctype.h>             |
// | /[a-zA-Z0-9]/.test(c)      | isalnum(c) from <ctype.h>             |
// | s === ""                   | s[0] == '\0' or strlen(s) == 0        |
//
// C GOTCHAS:
// - Strings are null-terminated char arrays: "hello" = ['h','e','l','l','o','\0']
// - strlen() is O(n) - walks until \0. Cache the length!
// - Characters are just integers: 'A' == 65, 'a' == 97
// - tolower/isalnum need <ctype.h> header
// - Watch for signed char issues: cast to (unsigned char) for ctype functions

#include <stdio.h>
#include <string.h>
#include <ctype.h>
#include <assert.h>

// Returns 1 if palindrome, 0 if not
int is_palindrome(const char* s) {
    // TODO: Implement using two pointers
    // Hint: Skip non-alphanumeric with isalnum(), compare with tolower()
    int l =0;
    int r= strlen(s) -1;

    while (l < r) {
        while (l < r && !isalnum((unsigned char)s[l])) {
            l++;
        }

        while (l < r && !isalnum((unsigned char)s[r])) {
            r--;
        }

        if (tolower((unsigned char)s[l]) != tolower((unsigned char)s[r])) {
            return 0;
        }
        l++;
        r--;
    }
    return 1; // Replace with your implementation
}

// ==================== TESTS ====================

void test_basic_palindrome() {
    assert(is_palindrome("A man, a plan, a canal: Panama") == 1);
    printf("Test basic_palindrome: PASSED\n");
}

void test_not_palindrome() {
    assert(is_palindrome("race a car") == 0);
    printf("Test not_palindrome: PASSED\n");
}

void test_empty_after_cleaning() {
    assert(is_palindrome(" ") == 1);
    printf("Test empty_after_cleaning: PASSED\n");
}

void test_single_char() {
    assert(is_palindrome("a") == 1);
    printf("Test single_char: PASSED\n");
}

void test_two_same_chars() {
    assert(is_palindrome("aa") == 1);
    printf("Test two_same_chars: PASSED\n");
}

void test_two_different_chars() {
    assert(is_palindrome("ab") == 0);
    printf("Test two_different_chars: PASSED\n");
}

void test_mixed_case() {
    assert(is_palindrome("Aa") == 1);
    printf("Test mixed_case: PASSED\n");
}

void test_numbers_only() {
    assert(is_palindrome("12321") == 1);
    printf("Test numbers_only: PASSED\n");
}

void test_numbers_not_palindrome() {
    assert(is_palindrome("12345") == 0);
    printf("Test numbers_not_palindrome: PASSED\n");
}

void test_alphanumeric_mix() {
    assert(is_palindrome("a1b2b1a") == 1);
    printf("Test alphanumeric_mix: PASSED\n");
}

int main() {
    printf("\n=== Valid Palindrome - Two Pointers ===\n\n");

    test_basic_palindrome();
    test_not_palindrome();
    test_empty_after_cleaning();
    test_single_char();
    test_two_same_chars();
    test_two_different_chars();
    test_mixed_case();
    test_numbers_only();
    test_numbers_not_palindrome();
    test_alphanumeric_mix();

    printf("\n✓ All tests passed!\n\n");
    return 0;
}

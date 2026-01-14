# DSA LeetCode-Style Tutor

A local LeetCode-style learning environment for mastering Data Structures and Algorithms in **Rust** and **C**. Built for developers coming from JavaScript, Ruby, Go, and Python.

## Prerequisites

### Required
- **Claude Code CLI** - This tutor runs as a Claude Code skill
- **Rust** - Install via [rustup](https://rustup.rs/): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **Clang** - Comes with Xcode Command Line Tools: `xcode-select --install`

### Verify Installation
```bash
rustc --version    # Should show rustc 1.x.x
cargo --version    # Should show cargo 1.x.x
clang --version    # Should show Apple clang or LLVM
```

## Quick Start

1. Open this project in Claude Code:
   ```bash
   cd ~/Documents/personal_training/rust-and-c
   claude
   ```

2. Get your first problem:
   ```
   /dsa problem arrays easy
   ```

3. Write your solution in the generated files

4. Test your solution:
   ```
   /dsa test
   ```

## Commands Reference

| Command | Description | Example |
|---------|-------------|---------|
| `/dsa problem <topic> [difficulty]` | Get a new problem with test cases | `/dsa problem arrays easy` |
| `/dsa learn <topic>` | Learn a concept with explanations | `/dsa learn linked-list` |
| `/dsa hint` | Get a hint for current problem | `/dsa hint` |
| `/dsa test` | Run tests on your solution | `/dsa test` |
| `/dsa solution` | Show the full solution | `/dsa solution` |
| `/dsa next` | Get next problem in topic | `/dsa next` |

### Difficulty Levels
- **easy** - Basic implementation, single concept
- **medium** - Combines concepts, optimizations needed
- **hard** - Complex logic, multiple data structures

### Available Topics
| Topic | What You'll Learn |
|-------|-------------------|
| `arrays` | Vec, slices, two-pointer, sliding window |
| `linked-list` | Pointers, Box, ownership, node manipulation |
| `stack` | LIFO, parsing, monotonic stacks |
| `queue` | FIFO, BFS foundation |
| `hash-table` | HashMap, HashSet, counting patterns |
| `trees` | Recursion, BST, traversals |
| `graphs` | Adjacency list, BFS, DFS |
| `heap` | Priority queue, top-k problems |
| `dp` | Memoization, tabulation, subproblems |

## Typical Workflow

### Learning a New Topic

```
You: /dsa learn linked-list

Claude: [Explains concept with diagrams]
        [Shows JS/Python equivalent patterns]
        [Demonstrates Rust and C implementations]
        [Lists common operations and complexity]
```

### Solving a Problem

```
You: /dsa problem linked-list easy

Claude: ## Problem: Reverse Linked List

        Given the head of a singly linked list, reverse it.

        ### Examples
        Input: 1 -> 2 -> 3 -> 4 -> 5
        Output: 5 -> 4 -> 3 -> 2 -> 1

        [Creates starter files with 8 test cases]

        Files created:
        - rust/src/problems/linked_list_01.rs
        - c/src/problems/linked_list_01.c
```

```
You: [Write your solution]

You: /dsa test

Claude: Running tests...

        Rust:
        ✓ test_case_1 - basic reversal
        ✓ test_case_2 - single element
        ✗ test_case_3 - empty list
          Expected: None, Got: panic

        3/8 tests passed
```

```
You: /dsa hint

Claude: Think about what happens when head is None.
        In Rust, you need to handle Option<T> explicitly...
```

```
You: [Fix and re-test]

You: /dsa test

Claude: All 8 tests passed! ✓

        Ready for next problem? Try: /dsa next
```

## Project Structure

```
rust-and-c/
├── README.md              # This file
├── claude.md              # Project context for Claude
│
├── rust/
│   ├── Cargo.toml         # Rust project config
│   └── src/
│       ├── main.rs        # Entry point
│       ├── lib.rs         # Library root
│       └── problems/      # Your solutions
│           ├── mod.rs     # Module declarations
│           ├── arrays_01.rs
│           ├── arrays_02.rs
│           └── ...
│
├── c/
│   ├── Makefile           # Build configuration
│   ├── include/           # Header files
│   └── src/
│       └── problems/      # Your solutions
│           ├── arrays_01.c
│           ├── arrays_02.c
│           └── ...
│
└── .claude/
    └── skills/
        └── dsa.md         # The tutor skill
```

## Running Tests Manually

### Rust
```bash
# Run all tests
cd rust && cargo test

# Run specific problem
cd rust && cargo test arrays_01

# Run with output visible
cd rust && cargo test arrays_01 -- --nocapture
```

### C
```bash
# Build all problems
cd c && make

# Build and run specific problem
cd c && make run P=arrays_01

# Run all tests
cd c && make test

# List available problems
cd c && make list
```

## Language Crash Course

### For JavaScript/Python/Ruby Developers

#### Rust Essentials

```rust
// Variables (immutable by default)
let x = 5;           // immutable
let mut y = 5;       // mutable

// Arrays/Vectors (like JS arrays)
let mut arr = vec![1, 2, 3];  // dynamic array
arr.push(4);                   // [1, 2, 3, 4]
let len = arr.len();           // 4

// Iteration
for num in &arr {              // & = borrow, don't consume
    println!("{}", num);
}

// HashMap (like JS object/Python dict)
use std::collections::HashMap;
let mut map = HashMap::new();
map.insert("key", 42);
let val = map.get("key");      // Returns Option<&V>

// Option (no null!)
let maybe: Option<i32> = Some(5);
match maybe {
    Some(x) => println!("{}", x),
    None => println!("nothing"),
}

// The ? operator (like Go's if err != nil)
fn might_fail() -> Option<i32> {
    let val = some_operation()?;  // returns None if None
    Some(val + 1)
}
```

#### C Essentials

```c
#include <stdio.h>
#include <stdlib.h>

// Variables
int x = 5;
int* ptr = &x;     // pointer to x
int val = *ptr;    // dereference: val = 5

// Dynamic arrays (YOU manage memory)
int* arr = malloc(10 * sizeof(int));
if (arr == NULL) {
    // handle allocation failure
}
arr[0] = 42;
free(arr);         // YOU must free!

// Structs (like objects)
struct Node {
    int val;
    struct Node* next;
};

// Create on heap
struct Node* node = malloc(sizeof(struct Node));
node->val = 5;           // -> for pointer access
node->next = NULL;

// Always free what you malloc
free(node);
```

### Common Gotchas

| Situation | JS/Python | Rust | C |
|-----------|-----------|------|---|
| Empty array | `[]` | `vec![]` or `Vec::new()` | `NULL` or `malloc(0)` |
| Check empty | `arr.length === 0` | `arr.is_empty()` | `arr == NULL \|\| len == 0` |
| Last element | `arr[arr.length-1]` | `arr.last()` → `Option` | `arr[len-1]` (check bounds!) |
| Copy array | `[...arr]` | `arr.clone()` | `memcpy` manual |
| Null check | `if (x)` | `if let Some(x) = opt` | `if (ptr != NULL)` |

## Recommended Learning Path

### Phase 1: Foundations (Arrays & Hashing)
```
/dsa learn arrays
/dsa problem arrays easy      # Two Sum
/dsa problem arrays easy      # Contains Duplicate
/dsa problem arrays medium    # Product of Array Except Self
```

**Goal**: Get comfortable with Vec/malloc, iteration, HashMap basics.

### Phase 2: Pointers & Memory (Linked Lists)
```
/dsa learn linked-list
/dsa problem linked-list easy    # Reverse Linked List
/dsa problem linked-list easy    # Merge Two Sorted Lists
/dsa problem linked-list medium  # Remove Nth From End
```

**Goal**: Understand ownership (Rust) and manual memory (C).

### Phase 3: Stacks & Recursion
```
/dsa learn stack
/dsa problem stack easy       # Valid Parentheses
/dsa problem stack medium     # Min Stack
/dsa learn trees
/dsa problem trees easy       # Max Depth of Binary Tree
```

**Goal**: Master stack-based iteration and recursive thinking.

### Phase 4: Graphs & Advanced
```
/dsa learn graphs
/dsa problem graphs medium    # Number of Islands
/dsa learn dp
/dsa problem dp easy          # Climbing Stairs
/dsa problem dp medium        # Coin Change
```

**Goal**: Apply all concepts to complex problems.

## Tips for Success

1. **Do both languages** - Solving in both Rust and C reinforces concepts differently

2. **Read compiler errors** - Rust's error messages are excellent teachers

3. **Start with tests** - Understand what the test expects before coding

4. **Use `/dsa hint` freely** - Hints teach patterns without spoiling solutions

5. **Compare solutions** - After solving, compare your approach to `/dsa solution`

6. **Track memory in C** - Every `malloc` needs a `free`

7. **Embrace Option in Rust** - It's better than null, trust it

## Troubleshooting

### Rust won't compile
```bash
# Check for syntax errors
cd rust && cargo check

# See detailed errors
cd rust && cargo build 2>&1
```

### C segmentation fault
```bash
# Compile with debug symbols
clang -g -fsanitize=address -o bin/debug src/problems/file.c

# Run with address sanitizer
./bin/debug
```

### Tests not found
Make sure the problem module is declared in `rust/src/problems/mod.rs`:
```rust
pub mod arrays_01;  // Add this line
```

## Getting Help

- `/dsa hint` - Problem-specific hints
- `/dsa learn <topic>` - Concept explanations
- Ask Claude directly - "Why does Rust want me to use &mut here?"

---

Ready to start? Run:
```
/dsa problem arrays easy
```

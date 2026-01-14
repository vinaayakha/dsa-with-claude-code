# DSA LeetCode-Style Tutor - Rust & C

## About This Project
A local LeetCode-style learning environment for mastering DSA in Rust and C. Designed for developers coming from **JavaScript, Ruby, Go, and Python**.

## Quick Start
```
/dsa problem arrays easy    # Get a problem with test cases
/dsa hint                   # Get a hint
/dsa test                   # Run your tests
/dsa solution               # See the solution
/dsa learn linked-list      # Learn a concept
```

## Directory Structure
```
rust-and-c/
├── rust/
│   ├── src/
│   │   ├── lib.rs          # Module exports
│   │   └── problems/       # Your solutions
│   └── Cargo.toml
├── c/
│   ├── src/problems/       # Your C solutions
│   ├── include/            # Headers
│   └── Makefile
└── .claude/skills/dsa.md   # The tutor skill
```

## Language Bridge (For GC Language Devs)

### Coming from JavaScript/Python/Ruby

| You Know | Rust Equivalent | C Equivalent |
|----------|-----------------|--------------|
| `let arr = []` | `let mut arr = Vec::new()` | `int* arr = malloc(n * sizeof(int))` |
| `arr.push(x)` | `arr.push(x)` | manual resize or use fixed size |
| `arr.length` | `arr.len()` | track separately or `sizeof` |
| `for x in arr` | `for x in &arr` | `for(int i=0; i<n; i++)` |
| `{}` object | `struct` | `struct` |
| `null/None` | `Option<T>` | `NULL` pointer |
| GC cleans up | Ownership/Drop | YOU call `free()` |

### Coming from Go

| Go | Rust | C |
|----|------|---|
| `[]int` slice | `Vec<i32>` or `&[i32]` | `int*` + length |
| `make([]int, n)` | `vec![0; n]` | `calloc(n, sizeof(int))` |
| `map[K]V` | `HashMap<K,V>` | implement yourself or use lib |
| `&x` reference | `&x` borrow | `&x` address-of |
| `*p` deref | `*p` deref | `*p` deref |
| error returns | `Result<T,E>` | return codes or errno |

### Rust Key Concepts
```rust
// Ownership - only ONE owner
let s1 = String::from("hello");
let s2 = s1;  // s1 is MOVED, can't use s1 anymore!

// Borrowing - temporary access
let s = String::from("hello");
let len = calculate_length(&s);  // &s = borrow, s still valid

// Mutable borrow - one at a time
let mut s = String::from("hello");
let r = &mut s;  // only ONE mutable borrow allowed
```

### C Key Concepts
```c
// Manual memory - YOU allocate
int* arr = malloc(10 * sizeof(int));
if (arr == NULL) { /* handle error */ }

// YOU free when done
free(arr);
arr = NULL;  // good practice

// Pointers everywhere
int x = 5;
int* p = &x;    // p holds address of x
int val = *p;   // val = 5 (dereference)
```

## Build Commands

### Rust
```bash
cd rust && cargo test                           # Run all tests
cd rust && cargo test arrays_01 -- --nocapture  # Run specific problem
```

### C
```bash
cd c && make                                    # Build all
cd c && clang -Wall -g -I./include -o bin/test src/problems/arrays_01.c && ./bin/test
```

## What Claude Does

When you request a problem:
1. Shows LeetCode-style problem statement
2. Creates starter files with `todo!()` / placeholder
3. Generates **5-10 test cases** (basic, edge, tricky)
4. Provides run commands

When you need help:
- Explains concepts comparing to JS/Python/Go
- Points out memory/ownership gotchas
- Shows idiomatic patterns for both languages

## Problem Progression

**Week 1-2: Arrays & Hashing** (learn Vec, HashMap basics)
**Week 3-4: Linked Lists** (learn pointers, Box, ownership)
**Week 5-6: Stacks & Trees** (learn recursion, enums)
**Week 7-8: Graphs & DP** (combine everything)

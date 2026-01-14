CC = clang
CFLAGS = -Wall -Wextra -g -I./include
BIN_DIR = bin
PROB_DIR = src/problems

# Find all problem files
PROBLEMS = $(wildcard $(PROB_DIR)/*.c)
PROBLEM_BINS = $(patsubst $(PROB_DIR)/%.c,$(BIN_DIR)/%,$(PROBLEMS))

.PHONY: all clean test list

all: $(BIN_DIR) $(PROBLEM_BINS)
	@echo "Build complete!"
	@echo "Run individual problems: ./bin/<problem_name>"

$(BIN_DIR):
	mkdir -p $(BIN_DIR)

# Build each problem as a standalone executable with tests
$(BIN_DIR)/%: $(PROB_DIR)/%.c | $(BIN_DIR)
	$(CC) $(CFLAGS) -o $@ $<
	@echo "Built: $@"

# Run all problem tests
test: $(PROBLEM_BINS)
	@echo "=== Running all tests ==="
	@for bin in $(PROBLEM_BINS); do \
		echo "\n--- $$bin ---"; \
		$$bin || exit 1; \
	done
	@echo "\n=== All tests passed! ==="

# List available problems
list:
	@echo "Available problems:"
	@for prob in $(PROBLEMS); do \
		echo "  - $$(basename $$prob .c)"; \
	done

clean:
	rm -rf $(BIN_DIR)

# Quick compile and run a specific problem
# Usage: make run P=arrays_01
run: $(BIN_DIR)/$(P)
	./$(BIN_DIR)/$(P)

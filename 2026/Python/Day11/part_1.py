import functools
import os
import time


def part1_timer(func):
    """Decorator to measure the execution time of a function."""

    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        """Wrapper function to execute the decorated function and print its runtime."""
        start = time.perf_counter()
        result = func(*args, **kwargs)
        end = time.perf_counter()
        print(f"[{func.__name__}] Result: {result}")
        duration = end - start
        time_units = {
            "ns": (1e-6, 1e9),
            "us": (1e-3, 1e6),
            "ms": (1, 1e3),
            "s": (float("inf"), 1),
        }
        for unit, (threshold, multiplier) in time_units.items():
            if duration < threshold:
                print(f"[{func.__name__}] Time: {duration * multiplier:.4f} {unit}")
                break
        return result

    return wrapper


def part1_read_input() -> list:
    """Read and parse the input file."""
    input_path = os.path.join(os.path.dirname(__file__), "input.txt")
    program = []
    with open(input_path, "r", encoding="utf-8") as f:
        for line in f.read().strip().splitlines():
            parts = line.split()
            add = parts[2] == "acc"
            x = int(parts[4] if add else parts[2])
            cond, y = (parts[7], int(parts[8])) if len(parts) > 5 else (None, 0)
            program.append((add, x, cond, y))
    return program


@part1_timer
def part1_solve(data: list) -> int:
    """Calculate the solution for Part 1."""
    acc = 2026
    for add, x, cond, y in data:
        if cond == "<" and not acc < y or cond == ">" and not acc > y:
            continue
        acc = acc + x if add else x - acc
    return acc


def part1_main():
    """Execute the solution for Part 1."""
    input_data = part1_read_input()
    part1_solve(input_data)


if __name__ == "__main__":
    part1_main()
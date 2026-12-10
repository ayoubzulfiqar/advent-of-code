from collections import deque
from pathlib import Path
import sys

Coord = tuple[int, int]
GridMap = dict[Coord, str]
DistMap = dict[Coord, int]

DIRS: list[Coord] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
]


def solve_part_one(input_data: str) -> int:
    return _solve(input_data, _solve_block_1)


def _solve(input_data: str, solve_block) -> int:
    normalized = input_data.replace("\r\n", "\n").strip()
    if not normalized:
        return 0

    blocks = normalized.split("\n\n")
    res = 1
    for block in blocks:
        if not block.strip():
            continue
        res *= solve_block(block)
    return res


def _solve_block_1(block: str) -> int:
    grid = _parse(block)
    area_distances = _area_distances(grid)
    robots = _robots(grid)

    total = 0
    for robot, distances in zip(robots, area_distances):
        total += distances.get(robot, 0)
    return total


def _robots(grid: GridMap) -> list[Coord]:
    return _get_all(grid, "@")


def _area_distances(grid: GridMap) -> list[DistMap]:
    return [_dist(grid, pos) for pos in _get_all(grid, "S")]


# Finds all occurrences of ch in grid in horizontally ascending order (by col).
def _get_all(grid: GridMap, ch: str) -> list[Coord]:
    matches = [pos for pos, val in grid.items() if val == ch]
    matches.sort(key=lambda p: p[0])
    return matches


# Precomputes shortest distances from start to every accessible position in grid.
def _dist(grid: GridMap, start: Coord) -> DistMap:
    queue: deque[tuple[Coord, int]] = deque([(start, 0)])
    seen: set[Coord] = set()
    res: DistMap = {}

    while queue:
        pos, dist = queue.popleft()
        if pos in seen:
            continue
        seen.add(pos)
        res[pos] = dist

        for dx, dy in DIRS:
            nxt: Coord = (pos[0] + dx, pos[1] + dy)
            if grid.get(nxt, "#") != "#" and nxt not in seen:
                queue.append((nxt, dist + 1))

    return res


def _parse(block: str) -> GridMap:
    lines = [line for line in block.split("\n") if line]
    crow = len(lines)
    ccol = len(lines[0]) if crow > 0 else 0
    res: GridMap = {}

    for irow in range(crow):
        for icol in range(ccol):
            res[(icol, irow)] = lines[irow][icol]

    return res


def main() -> None:
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("input.txt")
    input_data = path.read_text(encoding="utf-8")
    print(solve_part_one(input_data))


if __name__ == "__main__":
    main()
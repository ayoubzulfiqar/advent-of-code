from collections import deque
import heapq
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


def solve_part_two(input_data: str) -> int:
    return _solve(input_data, _solve_block_2)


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


def _state_key(positions: list[Coord]) -> str:
    return "".join(f"{r[0]},{r[1]};" for r in positions)


def _solve_block_2(block: str) -> int:
    # A* search over simultaneous robot positions.
    grid = _parse(block)
    robots = _robots(grid)
    area_distances = _area_distances(grid)

    def heuristic(positions: list[Coord]) -> int:
        best = 0
        for pos, distances in zip(positions, area_distances):
            d = distances.get(pos, 0)
            if d > best:
                best = d
        return best

    open_set: list[tuple[int, int, int, list[Coord]]] = []
    counter = 0
    seen: set[str] = set()

    start_positions = list(robots)
    heapq.heappush(
        open_set,
        (heuristic(start_positions), counter, 0, start_positions),
    )
    counter += 1

    while open_set:
        _, _, dist, positions = heapq.heappop(open_set)

        k = _state_key(positions)
        if k in seen:
            continue
        seen.add(k)

        if all(grid.get(pos) == "S" for pos in positions):
            return dist

        for dx, dy in DIRS:
            next_positions: list[Coord] = []
            for pos in positions:
                candidate: Coord = (pos[0] + dx, pos[1] + dy)
                if grid.get(candidate, "#") != "#":
                    next_positions.append(candidate)
                else:
                    next_positions.append(pos)

            if _state_key(next_positions) not in seen:
                next_dist = dist + 1
                f_score = next_dist + heuristic(next_positions)
                heapq.heappush(open_set, (f_score, counter, next_dist, next_positions))
                counter += 1

    raise RuntimeError("No valid path found.")


def _robots(grid: GridMap) -> list[Coord]:
    return _get_all(grid, "@")


def _area_distances(grid: GridMap) -> list[DistMap]:
    return [_dist(grid, pos) for pos in _get_all(grid, "S")]


def _get_all(grid: GridMap, ch: str) -> list[Coord]:
    matches = [pos for pos, val in grid.items() if val == ch]
    matches.sort(key=lambda p: p[0])
    return matches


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
    print(solve_part_two(input_data))


if __name__ == "__main__":
    main()
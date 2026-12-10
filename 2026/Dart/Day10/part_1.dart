import 'dart:collection';
import 'dart:io';
import 'dart:math';

typedef Coord = (int, int);
typedef GridMap = Map<Coord, String>;
typedef DistMap = Map<Coord, int>;

const List<Coord> _dirs = [
  (1, 0),
  (-1, 0),
  (0, 1),
  (0, -1),
];

int solvePartOne(String input) => _solve(input, _solveBlock1);

int _solve(String input, int Function(String block) solveBlock) {
  final normalized = input.replaceAll('\r\n', '\n').trim();
  if (normalized.isEmpty) return 0;

  final blocks = normalized.split('\n\n');
  var res = 1;
  for (final block in blocks) {
    if (block.trim().isEmpty) continue;
    res *= solveBlock(block);
  }
  return res;
}

int _solveBlock1(String input) {
  final map = _parse(input);
  final areaDistances = _areaDistances(map);
  final robots = _robots(map);

  var total = 0;
  final count = min(robots.length, areaDistances.length);
  for (var i = 0; i < count; i++) {
    total += areaDistances[i][robots[i]] ?? 0;
  }
  return total;
}

List<Coord> _robots(GridMap map) => _getAll(map, '@');

List<DistMap> _areaDistances(GridMap map) =>
    _getAll(map, 'S').map((pos) => _dist(map, pos)).toList();

List<Coord> _getAll(GridMap map, String ch) {
  final matches = map.entries
      .where((entry) => entry.value == ch)
      .map((entry) => entry.key)
      .toList();
  matches.sort((a, b) => a.$1.compareTo(b.$1));
  return matches;
}

DistMap _dist(GridMap map, Coord start) {
  final queue = Queue<(Coord, int)>();
  final seen = <Coord>{};
  final DistMap res = {};

  queue.add((start, 0));
  while (queue.isNotEmpty) {
    final (pos, dist) = queue.removeFirst();
    if (!seen.add(pos)) {
      continue;
    }
    res[pos] = dist;

    for (final dir in _dirs) {
      final Coord next = (pos.$1 + dir.$1, pos.$2 + dir.$2);
      if ((map[next] ?? '#') != '#' && !seen.contains(next)) {
        queue.add((next, dist + 1));
      }
    }
  }
  return res;
}

GridMap _parse(String input) {
  final lines = input.split('\n').where((line) => line.isNotEmpty).toList();
  final crow = lines.length;
  final ccol = crow > 0 ? lines[0].length : 0;
  final GridMap res = {};

  for (var irow = 0; irow < crow; irow++) {
    for (var icol = 0; icol < ccol; icol++) {
      res[(icol, irow)] = lines[irow][icol];
    }
  }
  return res;
}

void main(List<String> args) {
  final path = args.isNotEmpty ? args.first : 'input.txt';
  final input = File(path).readAsStringSync();
  print(solvePartOne(input));
}
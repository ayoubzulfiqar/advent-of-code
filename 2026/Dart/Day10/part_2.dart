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

int solvePartTwo(String input) => _solve(input, _solveBlock2);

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

int _solveBlock2(String input) {
  final map = _parse(input);
  final robots = _robots(map);
  final areaDistances = _areaDistances(map);

  String keyOf(List<Coord> positions) {
    final sb = StringBuffer();
    for (final r in positions) {
      sb.write('${r.$1},${r.$2};');
    }
    return sb.toString();
  }

  int heuristic(List<Coord> positions) {
    var best = 0;
    final count = min(positions.length, areaDistances.length);
    for (var i = 0; i < count; i++) {
      final d = areaDistances[i][positions[i]] ?? 0;
      if (d > best) {
        best = d;
      }
    }
    return best;
  }

  final openSet = _MinHeap<_AStarNode>((a, b) => a.fScore.compareTo(b.fScore));
  final seen = <String>{};

  final startState = List<Coord>.from(robots);
  openSet.push(_AStarNode(startState, 0, heuristic(startState)));

  while (openSet.isNotEmpty) {
    final current = openSet.pop();
    final positions = current.positions;
    final dist = current.dist;

    final k = keyOf(positions);
    if (!seen.add(k)) {
      continue;
    }

    if (positions.every((pos) => map[pos] == 'S')) {
      return dist;
    }

    for (final dir in _dirs) {
      final List<Coord> nextPositions = [];
      for (final pos in positions) {
        final Coord candidate = (pos.$1 + dir.$1, pos.$2 + dir.$2);
        if ((map[candidate] ?? '#') != '#') {
          nextPositions.add(candidate);
        } else {
          nextPositions.add(pos);
        }
      }

      if (!seen.contains(keyOf(nextPositions))) {
        final nextDist = dist + 1;
        openSet.push(
          _AStarNode(nextPositions, nextDist, nextDist + heuristic(nextPositions)),
        );
      }
    }
  }

  throw StateError('No valid path found.');
}

class _AStarNode {
  final List<Coord> positions;
  final int dist;
  final int fScore;

  _AStarNode(this.positions, this.dist, this.fScore);
}

class _MinHeap<T> {
  final List<T> _heap = [];
  final int Function(T a, T b) _compare;

  _MinHeap(this._compare);

  bool get isNotEmpty => _heap.isNotEmpty;

  void push(T value) {
    _heap.add(value);
    _siftUp(_heap.length - 1);
  }

  T pop() {
    final top = _heap.first;
    final last = _heap.removeLast();
    if (_heap.isNotEmpty) {
      _heap[0] = last;
      _siftDown(0);
    }
    return top;
  }

  void _siftUp(int index) {
    var i = index;
    while (i > 0) {
      final parent = (i - 1) >> 1;
      if (_compare(_heap[i], _heap[parent]) < 0) {
        final tmp = _heap[i];
        _heap[i] = _heap[parent];
        _heap[parent] = tmp;
        i = parent;
      } else {
        break;
      }
    }
  }

  void _siftDown(int index) {
    var i = index;
    final length = _heap.length;
    while (true) {
      final left = (i << 1) + 1;
      final right = left + 1;
      var smallest = i;

      if (left < length && _compare(_heap[left], _heap[smallest]) < 0) {
        smallest = left;
      }
      if (right < length && _compare(_heap[right], _heap[smallest]) < 0) {
        smallest = right;
      }
      if (smallest != i) {
        final tmp = _heap[i];
        _heap[i] = _heap[smallest];
        _heap[smallest] = tmp;
        i = smallest;
      } else {
        break;
      }
    }
  }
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
  print(solvePartTwo(input));
}
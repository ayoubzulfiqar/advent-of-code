// Dart port of Day6.solve2
import 'dart:io';

const int gridSize = 2027;

class GridState {
  final int from, to, area;
  final bool toFrom;
  const GridState(this.from, this.to, this.area, this.toFrom);
}

GridState gridReader(List<Set<int>> grid, GridState gs, int w) {
  final f = gs.from, t = gs.to, a = gs.area;
  final toFrom = gs.toFrom;
  int area2 = a;
  if (f > area2) area2 = f;
  if (t > area2) area2 = t;

  GridState writeGrid(GridState n) {
    grid[f].add(t);
    grid[t].add(f);
    return n;
  }

  if (w == 10) return writeGrid(GridState(0, 0, area2, true));
  if (w == 44) return writeGrid(GridState(f, 0, area2, toFrom));
  if (w == 45) return GridState(f, 0, a, false);
  if (w >= 48 && w <= 57) {
    if (toFrom) return GridState(10 * f + w - 48, 0, a, true);
    return GridState(f, 10 * t + w - 48, a, false);
  }
  throw StateError('character: $w not recognised');
}

List<(int, List<int>)> findCorner(int area, List<Set<int>> grid) {
  final cs = <(int, List<int>)>[];
  for (int p = 1; p <= area; p++) {
    if (cs.length == 4) return cs;
    final s = grid[p];
    if (s.length == 2) cs.add((p, s.toList()));
  }
  throw StateError('no corner found (only ${cs.length})');
}

void buildDoubleGrid(
    int area, List<Set<int>> grid, List<int> toFirst, List<int> toSecond) {
  final corners = findCorner(area, grid);

  final fromFirst = List.generate(area + 1, (_) => <int>[]);
  final seenFirst = List.filled(area + 1, 0);
  final fromSecond = List.generate(area + 1, (_) => <int>[]);
  final seenSecond = List.filled(area + 1, 0);

  final (ca, na) = corners[0];
  final (cb, nb) = corners[1];
  final (cc, nc) = corners[2];

  seenFirst[ca] = 1;
  for (final p in na) {
    seenFirst[p] = 1;
    toFirst[p] = 1;
  }
  fromFirst[0] = [ca];
  fromFirst[1] = na;
  toFirst[ca] = 0;

  void pass(List<List<int>> from, List<int> to, List<int> seen, int startPos) {
    int pos = startPos;
    while (true) {
      final toSee = from[pos];
      if (toSee.isEmpty) return;
      final pn = <int>{};
      for (final x in toSee) pn.addAll(grid[x]);
      final nexts = <int>[];
      for (final n in pn) {
        if (seen[n] == 0) nexts.add(n);
      }
      nexts.sort();
      for (final n in nexts) {
        seen[n] = 1;
        to[n] = pos + 1;
      }
      from[pos + 1] = nexts;
      pos++;
    }
  }

  pass(fromFirst, toFirst, seenFirst, 1);

  final pb = toFirst[cb];
  final pc = toFirst[cc];
  final (c, n) = pb <= pc ? (cb, nb) : (cc, nc);

  seenSecond[c] = 1;
  for (final p in n) {
    seenSecond[p] = 1;
    toSecond[p] = 1;
  }
  fromSecond[0] = [c];
  fromSecond[1] = n;
  toSecond[c] = 0;
  pass(fromSecond, toSecond, seenSecond, 1);
}

(int, int) findCoords(bool isTest, int area, List<Set<int>> grid) {
  final toFirst = List.filled(area + 1, 0);
  final toSecond = List.filled(area + 1, 0);
  buildDoubleGrid(area, grid, toFirst, toSecond);

  final pa1 = toFirst[1], pa2 = toFirst[2];
  final pb1 = toSecond[1], pb2 = toSecond[2];

  final x1 = isTest ? 11 : 47;
  final y1 = isTest ? 20 : 30;
  final x2 = isTest ? 10 : 29;
  final y2 = isTest ? 22 : 59;

  final ss = <(int, int)>[(1, 1), (1, -1), (-1, 1), (-1, -1)];
  final dx = x2 - x1, dy = y2 - y1;

  (int, int) pickSigns(int target) {
    final matches =
        ss.where((s) => s.$1 * dx + s.$2 * dy == target).toList();
    if (matches.length != 1) throw StateError('signs not found');
    return matches[0];
  }

  final (sax, say) = pickSigns(pa2 - pa1);
  final (sbx, sby) = pickSigns(pb2 - pb1);

  final da = sax * x1 + say * y1 - pa1;
  final db = sbx * x1 + sby * y1 - pb1;
  final goal = isTest ? 7 : 2026;

  if (!((sbx == -sax && sby == say) ||
        (sbx == sax && sby == -say))) {
    throw StateError("the pairs don't match");
  }

  final dag = toFirst[goal];
  final dbg = toSecond[goal];

  int x, y;
  if (sax == sbx) {
    // Haskell `div` is floor; use >> 1 so negatives match.
    x = (sax * (da + db + dag + dbg)) >> 1;
    y = (say * (dag - dbg + da - db)) >> 1;
  } else {
    x = (sax * (dag - dbg + da - db)) >> 1;
    y = (say * (da + db + dag + dbg)) >> 1;
  }
  return (x, y);
}

(int, int) getCoords(bool isTest, String path) {
  final grid = List.generate(gridSize, (_) => <int>{});
  var gs = const GridState(0, 0, 0, true);
  for (final w in File(path).readAsBytesSync()) {
    gs = gridReader(grid, gs, w);
  }
  return findCoords(isTest, gs.area, grid);
}

void main(List<String> args) {
  final path = args.isNotEmpty ? args[0] : 'input.txt';
  final (x, y) = getCoords(false, path);
  print('$x, $y');
}
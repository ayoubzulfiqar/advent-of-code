// Dart port of Day6.solve1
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

  if (w == 10) return writeGrid(GridState(0, 0, area2, true));      // '\n'
  if (w == 44) return writeGrid(GridState(f, 0, area2, toFrom));    // ','
  if (w == 45) return GridState(f, 0, a, false);                    // '-'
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

int findMiddle(int area, List<Set<int>> grid) {
  final corners = findCorner(area, grid);

  final fromFirst = List.generate(area + 1, (_) => <int>[]);
  final seenFirst = List.filled(area + 1, 0);
  final fromSecond = List.generate(area + 1, (_) => <int>[]);
  final seenSecond = List.filled(area + 1, 0);

  final (ca, na) = corners[0];
  final (cb, nb) = corners[1];
  final (cc, nc) = corners[2];

  seenFirst[ca] = 1;
  for (final p in na) seenFirst[p] = 1;
  fromFirst[0] = [ca];
  fromFirst[1] = na;

  (List<int>, int, int, List<int>) firstPass(int startPos) {
    int pos = startPos;
    while (true) {
      final toSee = fromFirst[pos];
      if (toSee.isEmpty) throw StateError('firstPass: empty frontier at $pos');
      if (toSee.contains(cb)) return (toSee, pos, cb, nb);
      if (toSee.contains(cc)) return (toSee, pos, cc, nc);

      final pn = <int>{};
      for (final x in toSee) pn.addAll(grid[x]);
      final nexts = <int>[];
      for (final n in pn) {
        if (seenFirst[n] == 0) nexts.add(n);
      }
      nexts.sort();
      for (final n in nexts) seenFirst[n] = 1;
      fromFirst[pos + 1] = nexts;
      pos++;
    }
  }

  List<int> secondPass(int startPos, int goal) {
    int pos = startPos;
    while (true) {
      final toSee = fromSecond[pos];
      if (pos == goal) return toSee;
      if (toSee.isEmpty) {
        throw StateError('secondPass: empty frontier at $pos, goal=$goal');
      }
      final pn = <int>{};
      for (final x in toSee) pn.addAll(grid[x]);
      final nexts = <int>[];
      for (final n in pn) {
        if (seenSecond[n] == 0) nexts.add(n);
      }
      nexts.sort();
      for (final n in nexts) seenSecond[n] = 1;
      fromSecond[pos + 1] = nexts;
      pos++;
    }
  }

  final (firstDiag, pos, c, n) = firstPass(1);
  fromSecond[0] = [c];
  seenSecond[c] = 1;
  for (final p in n) seenSecond[p] = 1;
  fromSecond[1] = n;
  final secondDiag = secondPass(1, pos);

  final set2 = secondDiag.toSet();
  final inter = <int>[];
  for (final x in firstDiag) {
    if (set2.contains(x)) inter.add(x);
  }
  if (inter.length == 1) return inter[0];
  throw StateError("$inter doesn't have exactly one member");
}

int getMiddle(String path) {
  final grid = List.generate(gridSize, (_) => <int>{});
  var gs = const GridState(0, 0, 0, true);
  for (final w in File(path).readAsBytesSync()) {
    gs = gridReader(grid, gs, w);
  }
  return findMiddle(gs.area, grid);
}

void main(List<String> args) {
  final path = args.isNotEmpty ? args[0] : 'input.txt';
  print(getMiddle(path));
}
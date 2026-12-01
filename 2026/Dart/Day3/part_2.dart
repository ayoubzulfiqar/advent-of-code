import 'dart:io';

int divFloor(int a, int b) {
  int q = a ~/ b;
  if (a % b != 0 && ((a < 0) != (b < 0))) q--;
  return q;
}

void main() {
  final data = File('input.txt').readAsBytesSync();
  final vec = List<int>.filled(1 << 16, 0);
  var grid = <int>[];
  int x = 0, y = 0;
  for (final w in data) {
    if (w == 10) {
      x = 0; y++;
    } else if (w == 35) {
      final coords = (x << 8) | y;
      vec[coords] = 1;
      grid.add(coords);
      x++;
    } else if (w == 46) {
      x++;
    }
  }
  grid = grid.reversed.toList();
  int total = 0;
  final n = grid.length;
  for (int gi = 0; gi < n; gi++) {
    final p0 = grid[gi];
    final x0 = p0 >> 8;
    final y0 = p0 & 255;
    final parity0 = (x0 - y0) & 1;
    for (int gj = gi + 1; gj < n; gj++) {
      final p_ = grid[gj];
      final x1 = p_ >> 8;
      final y1 = p_ & 255;
      if (((x1 - y1) & 1) != parity0) continue;
      final dx = x0 - x1;
      final dy = y0 - y1;
      final diff = divFloor(dy - dx, 2);
      if (x1 >= x0) continue;
      final x2 = x1 - diff;
      final y2 = y0 - diff;
      final x3 = x0 + diff;
      final y3 = y1 + diff;
      if (x2 < 0 || y2 < 0 || x3 < 0 || y3 < 0 || x2 > 255 || y2 > 255 || x3 > 255 || y3 > 255) continue;
      final p2 = (x2 << 8) | y2;
      final p3 = (x3 << 8) | y3;
      if (vec[p2] == 0) continue;
      if (vec[p3] == 1) total++;
    }
  }
  print('result = $total');
}

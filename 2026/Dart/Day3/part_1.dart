import 'dart:io';

void main() {
  final data = File('input.txt').readAsBytesSync();
  final vec = List<int>.filled(1 << 16, 0);
  final grid = <int>[];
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
  int c = 0;
  final n = grid.length;
  for (int i = 0; i < n; i++) {
    final p = grid[i];
    final py = p & 255;
    for (int j = i + 1; j < n; j++) {
      final q = grid[j];
      if ((q & 255) != py) continue;
      final dx = (p - q) >> 8;
      if (dx > py) continue;
      if (vec[p - dx] == 1 && vec[q - dx] == 1) c++;
    }
  }
  print('result = $c');
}

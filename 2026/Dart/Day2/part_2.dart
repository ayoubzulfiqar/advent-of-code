import 'dart:io';

int colour(int w) {
  switch (w) {
    case 114: return 0;
    case 111: return 1;
    case 121: return 2;
    case 103: return 3;
    case 98: return 4;
    case 118: return 5;
  }
  return 0;
}

void main() {
  final data = File('input.txt').readAsBytesSync();
  int p = 0, l = 0;
  for (final w in data) {
    if (w == 10) continue;
    final pp = colour(w);
    if (pp != 0 && (p == 0 || pp < p)) p = pp;
    l++;
  }
  final res = p == 0 ? 6 * l : 6 * (l - 1) + p;
  print('result = $res');
}

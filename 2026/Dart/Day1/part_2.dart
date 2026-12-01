import 'dart:io';

void main() {
  final data = File('input.txt').readAsBytesSync();
  final ids = List<int>.filled(1000, 0);
  int cur = 0;
  for (final w in data) {
    if (w == 10) {
      ids[cur]++;
      cur = 0;
    } else {
      cur = cur * 10 + (w - 48);
    }
  }
  const big = 1 << 62;
  int hId = 0, hC = big, mId = 0, mC = big, lId = 0, lC = big;
  for (int p = 999; p >= 0; p--) {
    final c = ids[p];
    if (c == 0) continue;
    if (c > lC) continue;
    if (c > mC) {
      lId = p; lC = c;
    } else if (c > hC) {
      lId = mId; lC = mC;
      mId = p; mC = c;
    } else {
      lId = mId; lC = mC;
      mId = hId; mC = hC;
      hId = p; hC = c;
    }
  }
  print('result = ${hId * mId * lId}');
}

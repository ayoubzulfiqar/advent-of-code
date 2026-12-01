import 'dart:io';

int findShortest(List<int> bc) {
  final n = bc.length;
  var v = 1;
  var p = 0;
  while (true) {
    if (p >= v) return v;
    var i = p;
    var c = 63;
    var advance = false;
    while (i < n) {
      final w = bc[i];
      if (w == 63) {
        i += v;
        continue;
      }
      if (c == 63 || c == w) {
        c = w;
        i += v;
        continue;
      }
      advance = true;
      break;
    }
    if (advance) {
      v++;
      p = 0;
    } else if (i >= n) {
      p++;
    }
  }
}

void main() {
  final data = File('input.txt').readAsBytesSync();
  final lines = String.fromCharCodes(data).split('\n');
  var total = 0;
  for (final line in lines) {
    if (line.isNotEmpty) {
      total += findShortest(line.codeUnits);
    }
  }
  print('result = $total');
}

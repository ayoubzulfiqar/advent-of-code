import 'dart:io';

const limit = 10000;

class Button {
  final String kind;
  final int a;
  final int b;
  Button(this.kind, this.a, [this.b = 0]);
}

List<Button> parseButtons(String text) {
  final out = <Button>[];
  for (final seg in text.split('[')) {
    final end = seg.indexOf(']');
    if (end < 0) continue;
    final s = seg.substring(0, end).trim();
    if (s.isEmpty) continue;
    if (s.startsWith('*')) {
      out.add(Button('mult', int.parse(s.substring(1).trim())));
    } else if (s.startsWith('/')) {
      out.add(Button('div', int.parse(s.substring(1).trim())));
    } else if (s == 'oct') {
      out.add(Button('oct', 0));
    } else if (s == 'bksp') {
      out.add(Button('bksp', 0));
    } else if (s.contains('->')) {
      final parts = s.split('->');
      out.add(Button('sub', int.parse(parts[0].trim()), int.parse(parts[1].trim())));
    } else {
      out.add(Button('app', int.parse(s)));
    }
  }
  return out;
}

int subDigit(int c, int x, int repl) => c == x ? repl : c;

int applyButton(Button b, int y) {
  switch (b.kind) {
    case 'app':
      return 10 * y + b.a;
    case 'mult':
      return b.a * y;
    case 'div':
      return y ~/ b.a;
    case 'sub':
      final x = b.a;
      final repl = b.b;
      if (y < 10) return subDigit(y, x, repl);
      if (y < 100) {
        final q0 = y ~/ 10;
        final d0 = y % 10;
        return subDigit(d0, x, repl) + 10 * subDigit(q0, x, repl);
      }
      if (y < 1000) {
        final q0 = y ~/ 10;
        final d0 = y % 10;
        final q1 = q0 ~/ 10;
        final d1 = q0 % 10;
        return subDigit(d0, x, repl) + 10 * subDigit(d1, x, repl) + 100 * subDigit(q1, x, repl);
      }
      if (y < 10000) {
        final q0 = y ~/ 10;
        final d0 = y % 10;
        final q1 = q0 ~/ 10;
        final d1 = q0 % 10;
        final q2 = q1 ~/ 10;
        final d2 = q1 % 10;
        return subDigit(d0, x, repl) + 10 * subDigit(d1, x, repl) + 100 * subDigit(d2, x, repl) + 1000 * subDigit(q2, x, repl);
      }
      throw Exception('$y');
    case 'oct':
      var res = 0;
      for (var k = 0; k < 5; k++) {
        res += ((y >> (3 * k)) & 7) * _pow10(k);
      }
      return res;
    case 'bksp':
      return y ~/ 10;
  }
  throw Exception('bad button');
}

int _pow10(int k) {
  var r = 1;
  for (var i = 0; i < k; i++) r *= 10;
  return r;
}

void main() {
  final text = File('input.txt').readAsStringSync();
  final buttons = parseButtons(text);
  final seen = List<int>.filled(limit, 0);
  final toSee = List<int>.filled(limit, 0);
  seen[0] = 1;
  var pos = 1;
  var tot = 0;
  while (pos != 0) {
    pos--;
    final x = toSee[pos];
    for (final b in buttons) {
      final y = applyButton(b, x);
      if (y >= limit) continue;
      if (seen[y] == 1) continue;
      seen[y] = 1;
      toSee[pos] = y;
      pos++;
    }
    tot += x;
  }
  print('result = $tot');
}

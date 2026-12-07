// Dart port of Day7.solve1 — Gaussian elimination over 2D point vectors,
// solved for "SHOVEL".
import 'dart:io';

// ─────────────────────────────────────────────────────────────────────────────
// Exact rational. BigInt-backed so intermediate Gaussian elimination can't
// overflow (Haskell's `Rational` is unbounded — we match that exactly).
// ─────────────────────────────────────────────────────────────────────────────
class Fraction implements Comparable<Fraction> {
  final BigInt num, den;
  Fraction._(this.num, this.den);

  factory Fraction(int n, [int d = 1]) =>
      Fraction.fromBig(BigInt.from(n), BigInt.from(d));

  factory Fraction.fromBig(BigInt n, BigInt d) {
    if (d == BigInt.zero) throw ArgumentError('zero denominator');
    if (d.isNegative) {
      n = -n;
      d = -d;
    }
    final g = n.gcd(d);
    if (g > BigInt.one) {
      n = n ~/ g;
      d = d ~/ g;
    }
    return Fraction._(n, d);
  }

  static final zero = Fraction(0);
  static final one = Fraction(1);

  Fraction operator +(Fraction o) =>
      Fraction.fromBig(num * o.den + o.num * den, den * o.den);
  Fraction operator -(Fraction o) =>
      Fraction.fromBig(num * o.den - o.num * den, den * o.den);
  Fraction operator *(Fraction o) =>
      Fraction.fromBig(num * o.num, den * o.den);
  Fraction operator /(Fraction o) =>
      Fraction.fromBig(num * o.den, den * o.num);
  Fraction operator -() => Fraction._(-num, den);

  bool get isZero => num == BigInt.zero;
  bool get isInteger => den == BigInt.one;
  int get intValue => (num ~/ den).toInt();

  @override
  bool operator ==(Object o) => o is Fraction && num == o.num && den == o.den;
  @override
  int get hashCode => Object.hash(num, den);
  @override
  int compareTo(Fraction o) => (num * o.den).compareTo(o.num * den);
  @override
  String toString() => den == BigInt.one ? '$num' : '$num/$den';
}

// ─────────────────────────────────────────────────────────────────────────────
// One equation:  Σ coefs[k] · value[k]  =  (rx, ry)   in ℝ²
// ─────────────────────────────────────────────────────────────────────────────
class Row {
  final Map<int, Fraction> coefs;
  final Fraction rx, ry;
  Row(this.coefs, this.rx, this.ry);
}

// ─────────────────────────────────────────────────────────────────────────────
// `intify` — matches Haskell: `foldr (\c i -> (i << 8) + ord c) 0`.
// (foldr and foldl agree here: the recurrence is associative.)
// ─────────────────────────────────────────────────────────────────────────────
int intify(String s) {
  var i = 0;
  for (var k = 0; k < s.length; k++) {
    i = (i << 8) + s.codeUnitAt(k);
  }
  return i;
}

// ─────────────────────────────────────────────────────────────────────────────
// Minimal cursor parser for one line (FlatParse equivalent).
// ─────────────────────────────────────────────────────────────────────────────
class LineParser {
  final String s;
  int pos = 0;
  LineParser(this.s);

  bool get atEnd => pos >= s.length;
  int get peek => pos < s.length ? s.codeUnitAt(pos) : -1;
  int next() => s.codeUnitAt(pos++);

  void expect(String str) {
    if (!s.startsWith(str, pos)) {
      throw StateError('expected "$str" at $pos in "$s"');
    }
    pos += str.length;
  }

  bool tryConsume(String str) {
    if (s.startsWith(str, pos)) {
      pos += str.length;
      return true;
    }
    return false;
  }

  void expectEnd() {
    if (pos < s.length) {
      throw StateError('trailing: "${s.substring(pos)}" at $pos in "$s"');
    }
  }

  int parseDecimal() {
    final start = pos;
    while (pos < s.length) {
      final c = s.codeUnitAt(pos);
      if (c < 48 || c > 57) break;
      pos++;
    }
    if (start == pos) throw StateError('expected digits at $start in "$s"');
    return int.parse(s.substring(start, pos));
  }

  int parsePosNeg() {
    if (atEnd) throw StateError('eof in parsePosNeg');
    final c = next();
    final int sign;
    if (c == 43) {
      sign = 1;
    } else if (c == 45) {
      sign = -1;
    } else {
      throw StateError('unrecognised sign: $c');
    }
    return sign * parseDecimal();
  }

  int parsePoint() {
    final start = pos;
    while (pos < s.length) {
      final c = s.codeUnitAt(pos);
      if (c == 32 || c == 10) break;
      pos++;
    }
    if (start == pos) throw StateError('expected point at $start in "$s"');
    final word = s.substring(start, pos);
    if (pos < s.length) {
      final c = s.codeUnitAt(pos);
      if (c == 32 || c == 10) pos++;
    }
    return intify(word);
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// parseLine — mirrors the FlatParse `switch`:
//   "<P> is at X,Y"          -> P = (X, Y)
//   "<P> is between A and B" -> P = (A + B) / 2
//   "<P> is X,Y from Q"      -> P = Q + (X, Y)
// ─────────────────────────────────────────────────────────────────────────────
Row parseLine(String line) {
  final p = LineParser(line);
  final point = p.parsePoint();
  p.expect('is ');

  if (p.tryConsume('at ')) {
    final x = p.parseDecimal();
    p.expect(',');
    final y = p.parseDecimal();
    p.expectEnd();
    return Row({point: Fraction.one}, Fraction(x), Fraction(y));
  }

  if (p.tryConsume('between ')) {
    final p1 = p.parsePoint();
    p.expect('and ');
    final p2 = p.parsePoint();
    p.expectEnd();
    final m = <int, Fraction>{};
    void add(int k, Fraction v) => m[k] = (m[k] ?? Fraction.zero) + v;
    add(point, Fraction(2));
    add(p1, Fraction(-1));
    add(p2, Fraction(-1));
    m.removeWhere((_, v) => v.isZero);
    return Row(m, Fraction.zero, Fraction.zero);
  }

  final x = p.parsePosNeg();
  p.expect(',');
  final y = p.parsePosNeg();
  p.expect(' from ');
  final from = p.parsePoint();
  p.expectEnd();
  final m = <int, Fraction>{};
  void add(int k, Fraction v) => m[k] = (m[k] ?? Fraction.zero) + v;
  add(point, Fraction.one);
  add(from, Fraction(-1));
  m.removeWhere((_, v) => v.isZero);
  return Row(m, Fraction(x), Fraction(y));
}

// ─────────────────────────────────────────────────────────────────────────────
// reduce — insert one equation into the system, eliminating against any
// existing pivot at the same key first.
// ─────────────────────────────────────────────────────────────────────────────
Map<int, Row> reduce(Map<int, Row> system, Row newRow) {
  var coefs = Map<int, Fraction>.from(newRow.coefs);
  var rx = newRow.rx, ry = newRow.ry;

  while (true) {
    if (coefs.isEmpty) {
      if (rx.isZero && ry.isZero) return system;
      throw StateError('non-null rhs: ($rx, $ry)');
    }

    int? minKey;
    for (final k in coefs.keys) {
      if (minKey == null || k < minKey) minKey = k;
    }
    final pos = minKey!;
    final coef = coefs[pos]!;
    if (coef.isZero) {
      coefs.remove(pos);
      continue;
    }

    final existing = system[pos];
    if (existing == null) {
      final normalized = <int, Fraction>{};
      for (final e in coefs.entries) {
        normalized[e.key] = e.value / coef;
      }
      system[pos] = Row(normalized, rx / coef, ry / coef);
      return system;
    }

    final next = Map<int, Fraction>.from(coefs);
    for (final e in existing.coefs.entries) {
      final v = (next[e.key] ?? Fraction.zero) - coef * e.value;
      if (v.isZero) {
        next.remove(e.key);
      } else {
        next[e.key] = v;
      }
    }
    coefs = next;
    rx = rx - coef * existing.rx;
    ry = ry - coef * existing.ry;
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// solveFor — back-substitute `pos` through the reduced system.
// ─────────────────────────────────────────────────────────────────────────────
(Fraction, Fraction)? solveFor(Map<int, Row> system, int pos) {
  var coefs = <int, Fraction>{pos: Fraction.one};
  var rx = Fraction.zero, ry = Fraction.zero;

  while (true) {
    if (coefs.isEmpty) return (-rx, -ry);
    int? minKey;
    for (final k in coefs.keys) {
      if (minKey == null || k < minKey) minKey = k;
    }
    final p = minKey!;
    final coef = coefs[p]!;
    final row = system[p];
    if (row == null) return null;

    final next = Map<int, Fraction>.from(coefs);
    for (final e in row.coefs.entries) {
      final v = (next[e.key] ?? Fraction.zero) - coef * e.value;
      if (v.isZero) {
        next.remove(e.key);
      } else {
        next[e.key] = v;
      }
    }
    coefs = next;
    rx = rx - coef * row.rx;
    ry = ry - coef * row.ry;
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// Driver
// ─────────────────────────────────────────────────────────────────────────────
Map<int, Row> parseSystem(String input) {
  final system = <int, Row>{};
  for (var line in input.split('\n')) {
    if (line.endsWith('\r')) line = line.substring(0, line.length - 1);
    if (line.isEmpty) continue;
    reduce(system, parseLine(line));
  }
  return system;
}

(int, int) getResult(String path) {
  final input = File(path).readAsStringSync();
  final system = parseSystem(input);
  const dest = 'SHOVEL';
  final goal = intify(dest);

  final result = solveFor(system, goal);
  if (result == null) {
    throw StateError("couldn't solve system for: $dest");
  }
  final (x, y) = result;
  if (x.isInteger && y.isInteger) {
    return (x.intValue, y.intValue);
  }
  throw StateError('non integral solution: ($x, $y)');
}

void main(List<String> args) {
  final path = args.isNotEmpty ? args[0] : 'input.txt';
  final (x, y) = getResult(path);
  print('$x, $y');
}
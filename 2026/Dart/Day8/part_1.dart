import 'dart:io';
import 'dart:math' as math;

const int magicNumber = 100000000000000;

// calcRound l n = floor(x) + 1
//   where c = n - l,  x = (-1 + sqrt(8c + 1)) / 2
int calcRound(int l, int n) {
  final c = (n - l).toDouble();
  final x = (-1 + math.sqrt(8 * c + 1)) / 2;
  return x.floor() + 1;
}

List<int> _range(int from, int to) {
  if (to < from) return const [];
  return List<int>.generate(to - from + 1, (i) => from + i);
}

List<int> _doReverse(List<int> lst, bool reversed) =>
    reversed ? lst.reversed.toList() : lst;

// Faithful translation of:
//   recurseFind l start end reversed
//     | start < l && end < l = doReverse [start .. end]
//     | start < l && reversed = recurseFind l l end reversed ++ doReverse [start .. l-1]
//     | start < l = doReverse [start .. l-1] ++ recurseFind l l end reversed
//     | ns == ne = recurseFind l newStart newEnd (not reversed)
//     | reversed = recurseFind l oe end reversed ++ recurseFind l start (oe-1) reversed
//     | otherwise = recurseFind l start (oe-1) reversed ++ recurseFind l oe end reversed
List<int> recurseFind(int l, int start, int end, bool reversed) {
  if (start < l && end < l) {
    return _doReverse(_range(start, end), reversed);
  }
  if (start < l && reversed) {
    return [
      ...recurseFind(l, l, end, reversed),
      ..._doReverse(_range(start, l - 1), reversed),
    ];
  }
  if (start < l) {
    return [
      ..._doReverse(_range(start, l - 1), reversed),
      ...recurseFind(l, l, end, reversed),
    ];
  }
  final ns = calcRound(l, start);
  final ne = calcRound(l, end);
  if (ns == ne) {
    // os == oe when ns == ne; js, je are positions within the round.
    final os = l + (ns * (ns - 1)) ~/ 2;
    final js = start - os;
    final je = end - os;
    final newStart = 2 * ns - 2 - je;
    final newEnd = 2 * ns - 2 - js; // = ne - 1 - js + ns - 1 with ns == ne
    return recurseFind(l, newStart, newEnd, !reversed);
  }
  final oe = l + (ne * (ne - 1)) ~/ 2;
  if (reversed) {
    return [
      ...recurseFind(l, oe, end, reversed),
      ...recurseFind(l, start, oe - 1, reversed),
    ];
  }
  return [
    ...recurseFind(l, start, oe - 1, reversed),
    ...recurseFind(l, oe, end, reversed),
  ];
}

// Parser for:
//   "Seed: <non-newline bytes>\n"
//   "Password start: <digits>\n"
//   "Password length: <digits>\n"
(List<int>, int, int) parseSeed(String input) {
  var pos = 0;

  const seedPrefix = "Seed: ";
  if (!input.startsWith(seedPrefix, pos)) {
    throw StateError('expected "Seed: " at $pos');
  }
  pos += seedPrefix.length;
  final seedStart = pos;
  while (pos < input.length && input.codeUnitAt(pos) != 10) {
    pos++;
  }
  if (pos >= input.length) throw StateError('expected newline after seed');
  final seed = <int>[];
  for (var i = seedStart; i < pos; i++) {
    seed.add(input.codeUnitAt(i));
  }
  pos++; // consume '\n'

  const startPrefix = "Password start: ";
  if (!input.startsWith(startPrefix, pos)) {
    throw StateError('expected "Password start: " at $pos');
  }
  pos += startPrefix.length;
  var e = pos;
  while (e < input.length) {
    final c = input.codeUnitAt(e);
    if (c < 48 || c > 57) break;
    e++;
  }
  if (e == pos) throw StateError('expected digits at $pos');
  final start = int.parse(input.substring(pos, e));
  pos = e;

  // Accept either '\n' or EOF — some editors strip the trailing newline.
  if (pos < input.length) {
    if (input.codeUnitAt(pos) != 10) {
      throw StateError('expected newline after start at $pos');
    }
    pos++;
  } else {
    // No length line at all — that's a malformed input.
    throw StateError('expected "Password length: " after start');
  }

  const lenPrefix = "Password length: ";
  if (!input.startsWith(lenPrefix, pos)) {
    throw StateError('expected "Password length: " at $pos');
  }
  pos += lenPrefix.length;
  e = pos;
  while (e < input.length) {
    final c = input.codeUnitAt(e);
    if (c < 48 || c > 57) break;
    e++;
  }
  if (e == pos) throw StateError('expected digits at $pos');
  final len = int.parse(input.substring(pos, e));
  pos = e;

  // Accept '\n' or EOF — many AoC inputs have no trailing newline.
  if (pos < input.length && input.codeUnitAt(pos) != 10) {
    throw StateError('expected newline or EOF after length at $pos');
  }

  return (seed, start, len);
}

String findHardPass(int offset, String input) {
  final (seed, startRaw, len) = parseSeed(input);
  final start = startRaw + offset;
  final l = seed.length;
  final charMap = recurseFind(l, start - 1, start + len - 2, false);
  final buf = StringBuffer();
  for (final idx in charMap) {
    buf.writeCharCode(seed[idx]);
  }
  return buf.toString();
}

void main(List<String> args) {
  final path = args.isNotEmpty ? args[0] : 'input.txt';
  final input = File(path).readAsStringSync();
  print(findHardPass(0, input));
}
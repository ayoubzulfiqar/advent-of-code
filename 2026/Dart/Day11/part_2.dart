import 'dart:io';

typedef Part2Instruction = (bool, BigInt, String?, BigInt);
typedef Part2Range = (BigInt, BigInt);

T part2Timer<T>(String name, T Function() func) {
  final stopwatch = Stopwatch()..start();
  final result = func();
  stopwatch.stop();

  print('[$name] Result: $result');

  final duration = stopwatch.elapsedMicroseconds / 1e6;

  final timeUnits = <String, (double, double)>{
    'ns': (1e-6, 1e9),
    'us': (1e-3, 1e6),
    'ms': (1.0, 1e3),
    's': (double.infinity, 1.0),
  };

  for (final entry in timeUnits.entries) {
    final unit = entry.key;
    final (threshold, multiplier) = entry.value;

    if (duration < threshold) {
      print('[$name] Time: ${(duration * multiplier).toStringAsFixed(4)} $unit');
      break;
    }
  }

  return result;
}

List<Part2Instruction> part2ReadInput() {
  final inputUri = Platform.script.resolve('input.txt');
  final content = File.fromUri(inputUri).readAsStringSync();

  final program = <Part2Instruction>[];

  for (final rawLine in content.trim().split(RegExp(r'\r\n|\r|\n'))) {
    final line = rawLine.trim();
    if (line.isEmpty) continue;

    final parts = line.split(RegExp(r'\s+'));

    final add = parts[2] == 'acc';
    final x = BigInt.parse(add ? parts[4] : parts[2]);

    String? cond;
    var y = BigInt.zero;

    if (parts.length > 5) {
      cond = parts[7];
      y = BigInt.parse(parts[8]);
    }

    program.add((add, x, cond, y));
  }

  return program;
}

BigInt part2MaxBig(BigInt a, BigInt b) =>
    a.compareTo(b) >= 0 ? a : b;

BigInt part2MinBig(BigInt a, BigInt b) =>
    a.compareTo(b) <= 0 ? a : b;

List<Part2Range> part2MergeRanges(List<Part2Range> ranges) {
  final sortedRanges = List<Part2Range>.of(ranges)
    ..sort((r1, r2) {
      final cmp = r1.$1.compareTo(r2.$1);
      if (cmp != 0) return cmp;
      return r1.$2.compareTo(r2.$2);
    });

  final merged = <Part2Range>[];

  for (final (a, b) in sortedRanges) {
    if (merged.isNotEmpty && a.compareTo(merged.last.$2 + BigInt.one) <= 0) {
      final lastA = merged.last.$1;
      final lastB = merged.last.$2;

      merged[merged.length - 1] = (lastA, part2MaxBig(lastB, b));
    } else {
      merged.add((a, b));
    }
  }

  return merged;
}

BigInt part2Solve(List<Part2Instruction> data) {
  final bound = BigInt.from(10).pow(30);
  final one = BigInt.one;

  var ranges = <Part2Range>[
    (BigInt.from(2026), BigInt.from(2026)),
  ];

  for (final (add, x, cond, y) in data.reversed) {
    var loC = BigInt.zero - bound;
    var hiC = bound;

    if (cond == '<') {
      hiC = y - one;
    } else if (cond == '>') {
      loC = y + one;
    }

    final found = <Part2Range>[];

    for (final (a, b) in ranges) {
      BigInt pa;
      BigInt pb;

      if (add) {
        pa = a - x;
        pb = b - x;
      } else {
        pa = x - b;
        pb = x - a;
      }

      final lo = part2MaxBig(pa, loC);
      final hi = part2MinBig(pb, hiC);

      if (lo.compareTo(hi) <= 0) {
        found.add((lo, hi));
      }

      if (cond == '<') {
        final lo2 = part2MaxBig(a, y);
        if (lo2.compareTo(b) <= 0) {
          found.add((lo2, b));
        }
      }

      if (cond == '>') {
        final hi2 = part2MinBig(b, y);
        if (a.compareTo(hi2) <= 0) {
          found.add((a, hi2));
        }
      }
    }

    ranges = part2MergeRanges(found);
  }

  var total = BigInt.zero;

  for (final (a, b) in ranges) {
    total += b - a + one;
  }

  return total;
}

void part2Main() {
  final inputData = part2ReadInput();
  part2Timer('part_2', () => part2Solve(inputData));
}

void main() {
  part2Main();
}
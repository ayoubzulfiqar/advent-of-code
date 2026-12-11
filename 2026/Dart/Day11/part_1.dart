import 'dart:io';

typedef Part1Instruction = (bool, BigInt, String?, BigInt);

T part1Timer<T>(String name, T Function() func) {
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

List<Part1Instruction> part1ReadInput() {
  final inputUri = Platform.script.resolve('input.txt');
  final content = File.fromUri(inputUri).readAsStringSync();

  final program = <Part1Instruction>[];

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

BigInt part1Solve(List<Part1Instruction> data) {
  var acc = BigInt.from(2026);

  for (final (add, x, cond, y) in data) {
    if ((cond == '<' && acc.compareTo(y) >= 0) ||
        (cond == '>' && acc.compareTo(y) <= 0)) {
      continue;
    }

    acc = add ? acc + x : x - acc;
  }

  return acc;
}

void part1Main() {
  final inputData = part1ReadInput();
  part1Timer('part_1', () => part1Solve(inputData));
}

void main() {
  part1Main();
}
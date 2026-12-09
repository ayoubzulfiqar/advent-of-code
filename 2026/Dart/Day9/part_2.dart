import 'dart:io';
import 'dart:typed_data';

const int cDot   = 46;
const int cPipe  = 124;
const int cDash  = 45;
const int cF     = 70;
const int cSeven = 55;
const int cL     = 76;
const int cJ     = 74;
const int cHash  = 35;

const List<int> shapeChars = [cPipe, cDash, cF, cSeven, cL, cJ];

const int mPU = 0x1B, mPD = 0x63, mPL = 0xD3, mPR = 0xAB;
const int mDU = 0xE5, mDD = 0x9D, mDL = 0x2D, mDR = 0x55;
const int mFU = 0xE5, mFD = 0x63, mFL = 0xD3, mFR = 0x55;
const int mSU = 0xE5, mSD = 0x63, mSL = 0x2D, mSR = 0xAB;
const int mLU = 0x1B, mLD = 0x9D, mLL = 0xD3, mLR = 0x55;
const int mJU = 0x1B, mJD = 0x9D, mJL = 0x2D, mJR = 0xAB;

int charIdx(int c) {
  switch (c) {
    case cDot:   return 0;
    case cPipe:  return 1;
    case cDash:  return 2;
    case cF:     return 3;
    case cSeven: return 4;
    case cL:     return 5;
    case cJ:     return 6;
    case cHash:  return 7;
    default:     return 7;
  }
}

final Uint8List optionTable = _buildOptionTable();

Uint8List _buildOptionTable() {
  final t = Uint8List(4096);
  for (int up = 0; up < 8; up++)
  for (int down = 0; down < 8; down++)
  for (int left = 0; left < 8; left++)
  for (int right = 0; right < 8; right++) {
    final idx = (up << 9) | (down << 6) | (left << 3) | right;
    int mask = 0;
    if (((mPU >> up) & 1) == 1 && ((mPD >> down) & 1) == 1 &&
        ((mPL >> left) & 1) == 1 && ((mPR >> right) & 1) == 1) mask |= 1;
    if (((mDU >> up) & 1) == 1 && ((mDD >> down) & 1) == 1 &&
        ((mDL >> left) & 1) == 1 && ((mDR >> right) & 1) == 1) mask |= 2;
    if (((mFU >> up) & 1) == 1 && ((mFD >> down) & 1) == 1 &&
        ((mFL >> left) & 1) == 1 && ((mFR >> right) & 1) == 1) mask |= 4;
    if (((mSU >> up) & 1) == 1 && ((mSD >> down) & 1) == 1 &&
        ((mSL >> left) & 1) == 1 && ((mSR >> right) & 1) == 1) mask |= 8;
    if (((mLU >> up) & 1) == 1 && ((mLD >> down) & 1) == 1 &&
        ((mLL >> left) & 1) == 1 && ((mLR >> right) & 1) == 1) mask |= 16;
    if (((mJU >> up) & 1) == 1 && ((mJD >> down) & 1) == 1 &&
        ((mJL >> left) & 1) == 1 && ((mJR >> right) & 1) == 1) mask |= 32;
    t[idx] = mask;
  }
  return t;
}

int getOptions(int up, int down, int left, int right) =>
    optionTable[(up << 9) | (down << 6) | (left << 3) | right];

int ctz(int x) {
  int n = 0;
  while ((x & 1) == 0) { x >>= 1; n++; }
  return n;
}

int popcount6(int x) {
  int n = 0;
  while (x != 0) { x &= x - 1; n++; }
  return n;
}

(Uint8List, int, int) parseGrid(Uint8List bytes) {
  int width = 0;
  for (int i = 0; i < bytes.length; i++) {
    if (bytes[i] == 10) { width = i; break; }
  }
  if (width > 0 && bytes[width - 1] == 13) width--;

  int height = 1;
  for (int i = 0; i < bytes.length; i++) {
    if (bytes[i] == 10 && i < bytes.length - 1) height++;
  }

  final grid = Uint8List(width * height);
  grid.fillRange(0, grid.length, cDot);
  int y = 0, x = 0;
  for (int i = 0; i < bytes.length; i++) {
    final b = bytes[i];
    if (b == 10) {
      y++; x = 0;
      if (y >= height) break;
    } else if (b != 13) {
      if (x < width) grid[y * width + x] = b;
      x++;
    }
  }
  return (grid, width, height);
}

(int, int) nextLocation(Uint8List grid, int width, int x, int y, int px, int py) {
  final current = grid[y * width + x];
  int nx = 0, ny = 0;
  if (current == cPipe  && py == y - 1) { ny = y + 1; nx = x; }
  if (current == cPipe  && py == y + 1) { ny = y - 1; nx = x; }
  if (current == cDash  && px == x - 1) { ny = y;     nx = x + 1; }
  if (current == cDash  && px == x + 1) { ny = y;     nx = x - 1; }
  if (current == cF     && py == y + 1) { ny = y;     nx = x + 1; }
  if (current == cF     && py == y)     { ny = y + 1; nx = x; }
  if (current == cSeven && py == y + 1) { ny = y;     nx = x - 1; }
  if (current == cSeven && py == y)     { ny = y + 1; nx = x; }
  if (current == cL     && py == y - 1) { ny = y;     nx = x + 1; }
  if (current == cL     && py == y)     { ny = y - 1; nx = x; }
  if (current == cJ     && py == y - 1) { ny = y;     nx = x - 1; }
  if (current == cJ     && py == y)     { ny = y - 1; nx = x; }
  return (nx, ny);
}

bool checkComplete(Uint8List grid, int width, int height) {
  int count = 0;
  for (int i = 0; i < grid.length; i++) {
    final c = grid[i];
    if (c == cDot) return false;
    if (c == cHash) continue;
    count++;
  }
  int x = 0, y = 0, px = 0, py = 1;
  int verifyCount = 0;
  int safety = 0;
  final limit = count * 2 + 10;
  while (true) {
    if (++safety > limit) return false;
    final (nx, ny) = nextLocation(grid, width, x, y, px, py);
    if (nx < 0 || nx >= width || ny < 0 || ny >= height) return false;
    px = x; py = y;
    x = nx; y = ny;
    verifyCount++;
    if (x == 0 && y == 0) break;
  }
  return count == verifyCount;
}

bool createsLoop(Uint8List grid, int width, int height, int startx, int starty) {
  int x = startx, y = starty;
  int px = -1, py = -1;
  final c = grid[y * width + x];
  if (c == cPipe)       { px = x;     py = y + 1; }
  else if (c == cDash)  { px = x + 1; py = y;     }
  else if (c == cF)     { px = x + 1; py = y;     }
  else if (c == cSeven) { px = x;     py = y + 1; }
  else if (c == cL)     { px = x;     py = y - 1; }
  else if (c == cJ)     { px = x;     py = y - 1; }
  int safety = 0;
  final limit = width * height * 2;
  while (true) {
    if (++safety > limit) return false;
    final (nx, ny) = nextLocation(grid, width, x, y, px, py);
    if (nx < 0 || nx >= width || ny < 0 || ny >= height) return false;
    if (nx == startx && ny == starty) {
      return !checkComplete(grid, width, height);
    }
    if (grid[ny * width + nx] == cDot) return false;
    px = x; py = y;
    x = nx; y = ny;
  }
}

(bool, bool) updateGrid(Uint8List grid, int width, int height) {
  bool updated = false;
  for (int y = 0; y < height; y++) {
    final rowBase = y * width;
    for (int x = 0; x < width; x++) {
      final p = rowBase + x;
      if (grid[p] != cDot) continue;
      int up = 7, down = 7, left = 7, right = 7;
      if (y > 0)            up    = charIdx(grid[p - width]);
      if (y < height - 1)   down  = charIdx(grid[p + width]);
      if (x > 0)            left  = charIdx(grid[p - 1]);
      if (x < width - 1)    right = charIdx(grid[p + 1]);
      final mask = getOptions(up, down, left, right);
      if (mask == 0) return (updated, false);
      if ((mask & (mask - 1)) == 0) {
        grid[p] = shapeChars[ctz(mask)];
        updated = true;
        if ((x != 0 || y != 0) && createsLoop(grid, width, height, x, y)) {
          return (updated, false);
        }
      }
    }
  }
  return (updated, true);
}

int calculateMs(Uint8List grid, int width, int height) {
  int total = 0;
  for (int y = 0; y < height; y++) {
    final rowBase = y * width;
    for (int x = 0; x < width; x++) {
      int v;
      switch (grid[rowBase + x]) {
        case cPipe:  v = 2;  break;
        case cDash:  v = 3;  break;
        case cF:     v = 5;  break;
        case cSeven: v = 7;  break;
        case cL:     v = 11; break;
        case cJ:     v = 13; break;
        default: continue;
      }
      total += v * ((y + 1) + x * 1000);
    }
  }
  return total;
}

int completeCircuit(Uint8List grid, int width, int height) {
  bool updating = true;
  while (updating) {
    final (u, v) = updateGrid(grid, width, height);
    updating = u;
    if (!v) return 0;
  }
  if (checkComplete(grid, width, height)) {
    return calculateMs(grid, width, height);
  }
  bool attempted = false;
  for (int possibilities = 2; possibilities <= 6; possibilities++) {
    for (int y = 0; y < height; y++) {
      final rowBase = y * width;
      for (int x = 0; x < width; x++) {
        final p = rowBase + x;
        if (grid[p] != cDot) continue;
        int up = 7, down = 7, left = 7, right = 7;
        if (y > 0)            up    = charIdx(grid[p - width]);
        if (y < height - 1)   down  = charIdx(grid[p + width]);
        if (x > 0)            left  = charIdx(grid[p - 1]);
        if (x < width - 1)    right = charIdx(grid[p + 1]);
        final mask = getOptions(up, down, left, right);
        if (mask == 0) return 0;
        if (popcount6(mask) != possibilities) continue;
        int bits = mask;
        while (bits != 0) {
          final idx = ctz(bits);
          bits &= bits - 1;
          attempted = true;
          final newGrid = Uint8List.fromList(grid);
          newGrid[p] = shapeChars[idx];
          final r = completeCircuit(newGrid, width, height);
          if (r != 0) return r;
        }
        if (attempted) return 0;
      }
    }
  }
  return 0;
}

Future<void> main() async {
  final bytes = await File('input.txt').readAsBytes();
  final (grid, width, height) = parseGrid(bytes);
  print(completeCircuit(grid, width, height));
}
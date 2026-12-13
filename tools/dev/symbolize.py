"""Names the guest functions in a crash report.  usage: symbolize.py <log> [map]"""
import bisect, re, sys
log = sys.argv[1]
mp = sys.argv[2] if len(sys.argv) > 2 else 'out/build/win-amd64/Release/superman_returns.map'
base, syms = None, []
for l in open(mp, encoding='utf-8', errors='replace'):
    m = re.search(r'load address is ([0-9a-f]+)', l)
    if m: base = int(m.group(1), 16)
    m = re.match(r'\s+[0-9a-f]{4}:[0-9a-f]{8}\s+(\S+)\s+([0-9a-f]{16})', l)
    if m and base is not None: syms.append((int(m.group(2), 16) - base, m.group(1)))
syms.sort(); keys = [s[0] for s in syms]
for l in open(log, encoding='utf-8', errors='replace'):
    m = re.search(r'superman_returns\.exe\+0x([0-9a-f]+)', l)
    if m and '[' in l:
        off = int(m.group(1), 16); i = bisect.bisect_right(keys, off) - 1
        l = f'{l.rstrip()}  {syms[i][1]}+0x{off - syms[i][0]:x}'
    if 'crash' in l or 'exception' in l or 'fault' in l or 'unhandled' in l or re.search(r'\[\s*\d+\]|\[sp', l): print(l.rstrip()[45:])

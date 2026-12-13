"""Extract a user-supplied Xbox 360 disc image (XDVDFS) into game/.

usage: python tools/extract_iso.py <game.iso> [out_dir]
"""
import hashlib, os, struct, sys

XEX_SHA256 = 'c8f243acd99de9a91f5ae4f409721c0e954e3d5eb96861419d3da07b8106db2b'
MAGIC = b'MICROSOFT*XBOX*MEDIA'
SECTOR = 2048

def entries(f, base, sector, size, prefix=()):
    if not size: return
    f.seek(base + sector * SECTOR); d = f.read(size)
    stack, seen = [0], set()
    while stack:
        o = stack.pop()
        if o in seen or o + 14 > len(d): continue
        seen.add(o)
        left, right, sec, sz, attr, n = struct.unpack_from('<HHIIBB', d, o)
        if left == 0xFFFF: continue
        name = d[o + 14:o + 14 + n].decode('latin1')
        if name in ('', '.', '..') or any(c in name for c in '/\\:'):
            raise ValueError(f'unsafe name in image: {name!r}')
        if left: stack.append(left * 4)
        if right: stack.append(right * 4)
        if attr & 0x10: yield from entries(f, base, sec, sz, prefix + (name,))
        else: yield prefix + (name,), sec, sz

def main():
    iso = sys.argv[1]; out = sys.argv[2] if len(sys.argv) > 2 else 'game'
    with open(iso, 'rb') as f:
        for base in (0, 0xFD90000, 0x2080000, 0x18300000):
            f.seek(base + 0x10000)
            if f.read(20) == MAGIC: break
        else: sys.exit('not an Xbox 360 disc image')
        root = struct.unpack('<II', f.read(8))
        for path, sec, sz in sorted(entries(f, base, *root)):
            if path[0].lower() == '$systemupdate': continue
            dst = os.path.join(out, *path); os.makedirs(os.path.dirname(dst) or '.', exist_ok=True)
            f.seek(base + sec * SECTOR); left = sz
            with open(dst, 'wb') as o:
                while left:
                    c = f.read(min(left, 4 << 20))
                    if not c: sys.exit(f'truncated image while reading {"/".join(path)}')
                    o.write(c); left -= len(c)
            print(f'{sz:>12} {"/".join(path)}')
    got = hashlib.sha256(open(os.path.join(out, 'default.xex'), 'rb').read()).hexdigest()
    if got != XEX_SHA256: sys.exit(f'unsupported default.xex: {got}')
    print('default.xex OK')

if __name__ == '__main__': main()

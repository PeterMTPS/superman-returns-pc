"""Sampling profiler for a running port: shows where the busy game threads spend their time.

  python tools/dev/sample.py [--at 60] [--samples 400] [--threads 6] [--depth 6]

Each sample suspends one thread for some microseconds, reads its registers and the top of its stack,
and resumes it. Nothing in the process is changed.
"""
import argparse, bisect, collections, ctypes as C, ctypes.wintypes as W, re, struct, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BUILD = ROOT / 'out/build/win-amd64/Release'
EXE = 'superman_returns.exe'
k32 = C.WinDLL('kernel32', use_last_error=True)
psapi = C.WinDLL('psapi', use_last_error=True)
for f, r, a in ((k32.OpenProcess, W.HANDLE, (W.DWORD, W.BOOL, W.DWORD)),
                (k32.OpenThread, W.HANDLE, (W.DWORD, W.BOOL, W.DWORD)),
                (k32.CreateToolhelp32Snapshot, W.HANDLE, (W.DWORD, W.DWORD)),
                (k32.SuspendThread, W.DWORD, (W.HANDLE,)), (k32.ResumeThread, W.DWORD, (W.HANDLE,)),
                (k32.GetThreadContext, W.BOOL, (W.HANDLE, C.c_void_p)),
                (k32.GetThreadTimes, W.BOOL, (W.HANDLE,) + (C.POINTER(C.c_ulonglong),) * 4),
                (k32.GetThreadDescription, C.c_long, (W.HANDLE, C.POINTER(C.c_wchar_p))),
                (k32.ReadProcessMemory, W.BOOL, (W.HANDLE, C.c_void_p, C.c_void_p, C.c_size_t, C.c_void_p)),
                (psapi.EnumProcessModules, W.BOOL, (W.HANDLE, C.POINTER(C.c_void_p), W.DWORD, C.POINTER(W.DWORD))),
                (psapi.GetModuleBaseNameW, W.DWORD, (W.HANDLE, C.c_void_p, W.LPWSTR, W.DWORD)),
                (psapi.GetModuleInformation, W.BOOL, (W.HANDLE, C.c_void_p, C.c_void_p, W.DWORD))):
    f.restype, f.argtypes = r, a


class ProcessEntry(C.Structure):
    _fields_ = [('size', W.DWORD), ('usage', W.DWORD), ('pid', W.DWORD), ('heap', C.c_size_t),
                ('module', W.DWORD), ('threads', W.DWORD), ('parent', W.DWORD), ('pri', W.LONG),
                ('flags', W.DWORD), ('exe', W.WCHAR * 260)]


class ThreadEntry(C.Structure):
    _fields_ = [('size', W.DWORD), ('usage', W.DWORD), ('tid', W.DWORD), ('pid', W.DWORD),
                ('base', W.LONG), ('delta', W.LONG), ('flags', W.DWORD)]


def entries(flag, kind, first, nxt):
    snap = k32.CreateToolhelp32Snapshot(flag, 0)
    e = kind(); e.size = C.sizeof(kind)
    ok = first(snap, C.byref(e))
    while ok:
        yield e
        ok = nxt(snap, C.byref(e))
    k32.CloseHandle(snap)


def find_process(wait):
    end = time.time() + wait
    while time.time() < end:
        for e in entries(2, ProcessEntry, k32.Process32FirstW, k32.Process32NextW):
            if e.exe.lower() == EXE:
                return e.pid
        time.sleep(0.2)
    sys.exit('the game did not start')


def load_map():
    syms, seen = [], set()
    base = 0x140000000
    for line in open(BUILD / 'superman_returns.map', encoding='utf-8', errors='replace'):
        m = re.match(r'\s*Preferred load address is ([0-9a-fA-F]+)', line)
        if m: base = int(m[1], 16)
        m = re.match(r'\s[0-9a-f]{4}:[0-9a-f]{8}\s+(\S+)\s+([0-9a-f]{16})\s', line)
        if m and (a := int(m[2], 16) - base) > 0 and a not in seen:
            seen.add(a); syms.append((a, m[1]))
    syms.sort()
    return [a for a, _ in syms], [n for _, n in syms]


def pretty(name):
    m = re.search(r'sub_[0-9A-F]{8}', name)
    return m[0] if m else name[:60]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--at', type=float, default=0, help='seconds after this script finds the game')
    ap.add_argument('--samples', type=int, default=400)
    ap.add_argument('--threads', type=int, default=6)
    ap.add_argument('--depth', type=int, default=6)
    ap.add_argument('--stacks', type=int, default=6)
    o = ap.parse_args()
    addrs, names = load_map()
    pid = find_process(60)
    time.sleep(o.at)
    proc = k32.OpenProcess(0x0410, False, pid)
    mods = (C.c_void_p * 512)(); need = W.DWORD()
    psapi.EnumProcessModules(proc, mods, C.sizeof(mods), C.byref(need))
    ranges = []
    for h in mods[:need.value // C.sizeof(C.c_void_p)]:
        buf = C.create_unicode_buffer(260); psapi.GetModuleBaseNameW(proc, h, buf, 260)
        info = (C.c_ulonglong * 3)(); psapi.GetModuleInformation(proc, h, info, 24)
        ranges.append((info[0], info[0] + (info[1] & 0xFFFFFFFF), buf.value))
    ranges.sort()
    starts = [r[0] for r in ranges]

    def where(a):
        i = bisect.bisect_right(starts, a) - 1
        if i < 0 or a >= ranges[i][1]:
            return None
        lo, _, mod = ranges[i]
        if mod.lower() != EXE:
            return mod, f'{mod}+0x{a - lo:x}'
        j = bisect.bisect_right(addrs, a - lo) - 1
        return EXE, pretty(names[j]) if j >= 0 else '?'

    threads = {}
    for e in entries(4, ThreadEntry, k32.Thread32First, k32.Thread32Next):
        if e.pid == pid:
            h = k32.OpenThread(0x004A, False, e.tid)  # suspend, get context, query information
            if h: threads[e.tid] = h

    def cpu(h):
        t = [C.c_ulonglong() for _ in range(4)]
        k32.GetThreadTimes(h, *map(C.byref, t))
        return (t[2].value + t[3].value) / 1e4

    before = {t: cpu(h) for t, h in threads.items()}
    time.sleep(1.0)
    busy = sorted(threads, key=lambda t: before[t] - cpu(threads[t]))[:o.threads]

    raw = C.create_string_buffer(1232 + 16)
    ctx = (C.addressof(raw) + 15) & ~15
    stack = C.create_string_buffer(4096)
    tops, chains = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
    for _ in range(o.samples):
        for tid in busy:
            h = threads[tid]
            C.memset(ctx, 0, 1232)
            C.c_uint32.from_address(ctx + 0x30).value = 0x00100003  # CONTEXT_CONTROL | CONTEXT_INTEGER
            if k32.SuspendThread(h) == 0xFFFFFFFF:
                continue
            ok = k32.GetThreadContext(h, ctx)
            rip, rsp = C.c_uint64.from_address(ctx + 0xF8).value, C.c_uint64.from_address(ctx + 0x98).value
            got = C.c_size_t()
            k32.ReadProcessMemory(proc, rsp, stack, 4096, C.byref(got))
            k32.ResumeThread(h)
            if not ok:
                continue
            top = where(rip)
            tops[tid][top[1] if top else hex(rip)] += 1
            chain = [top[1] if top and top[0] == EXE else (top[0] if top else '?')]
            for v in struct.unpack_from(f'<{got.value // 8}Q', stack):
                w = where(v)
                if w and w[0] == EXE and w[1].startswith('sub_') and w[1] != chain[-1]:
                    chain.append(w[1])
                    if len(chain) > o.depth:
                        break
            chains[tid][' < '.join(chain)] += 1
        time.sleep(0.002)
    for tid in busy:
        text = C.c_wchar_p(); k32.GetThreadDescription(threads[tid], C.byref(text))
        n = sum(tops[tid].values())
        print(f'== {text.value} ({tid}), {n} samples')
        print('   top: ' + ', '.join(f'{a} {100 * c // n}%' for a, c in tops[tid].most_common(8)))
        for c, k in chains[tid].most_common(o.stacks):
            print(f'   {100 * k // n:3}%  {c}')


main()

"""Compiles rust/shaders/float24_truncate_ps.hlsl, padded to the size of the shader it replaces.

usage: python tools/shaders/build_depth_ps.py   (Windows only, uses d3dcompiler_47.dll)
"""
import ctypes, os
from ctypes import byref, c_char_p, c_size_t, c_uint, c_void_p, cast, POINTER, string_at, WINFUNCTYPE

SIZE = 1164  # bytes of kFloat24TruncatePS in ReXGlue 0.14.0
PRIVATE_DATA = 10
root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'rust', 'shaders')
dll = ctypes.WinDLL('d3dcompiler_47.dll')

def blob(p):
    vt = cast(cast(p, POINTER(c_void_p))[0], POINTER(c_void_p))
    return string_at(WINFUNCTYPE(c_void_p, c_void_p)(vt[3])(p), WINFUNCTYPE(c_size_t, c_void_p)(vt[4])(p))

src = open(os.path.join(root, 'float24_truncate_ps.hlsl'), 'rb').read()
code, err = c_void_p(), c_void_p()
hr = dll.D3DCompile(src, c_size_t(len(src)), c_char_p(b'float24_truncate_ps'), None, None, b'main', b'ps_5_1',
                    c_uint(1 << 15), 0, byref(code), byref(err))  # D3DCOMPILE_OPTIMIZATION_LEVEL3
if hr: raise SystemExit(blob(err).decode())
b = blob(code)
for keep in (b, None):
    if keep is not None and len(keep) + 12 > SIZE:  # drop the reflection data when it does not fit
        out = c_void_p(); dll.D3DStripShader(keep, c_size_t(len(keep)), 1, byref(out)); b = blob(out)
pad = bytes(SIZE - len(b) - 12)
out = c_void_p(); hr = dll.D3DSetBlobPart(b, c_size_t(len(b)), PRIVATE_DATA, 0, pad, c_size_t(len(pad)), byref(out))
if hr: raise SystemExit(f'D3DSetBlobPart 0x{hr & 0xffffffff:08x}')
b = blob(out)
assert len(b) == SIZE, len(b)
open(os.path.join(root, 'float24_truncate_ps.dxbc'), 'wb').write(b)
print('float24_truncate_ps.dxbc', len(b), 'bytes')

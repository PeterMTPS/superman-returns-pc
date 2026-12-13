// Depth only pixel shader: converts the host depth to the 20e4 precision of the Xbox 360 depth
// buffer, so a later pass with an equal test sees the value that this pass stored.
//
// SV_Position is the only input. The vertex shader that the SDK translates for a draw with no pixel
// shader exports no interpolators, so its position is in o0. The SDK's own version of this shader
// expects 17 interpolators before it, and Direct3D 12 then rejects the pipeline.
void main(noperspective sample float4 position : SV_Position,
          out precise float depth : SV_DepthLessEqual) {
  // The host stores the [0, 2) range of the float24 format as [0, 1).
  precise float guest = saturate(position.z * 2.0f);
  uint bits = asuint(guest);
  if (bits >= 0x2E800000u) {
    uint dropped = (uint)max(116 - (int)((bits >> 23u) & 0xFFu), 3);
    guest = asfloat((bits >> dropped) << dropped);
  } else {
    guest = 0.0f;
  }
  depth = guest * 0.5f;
}

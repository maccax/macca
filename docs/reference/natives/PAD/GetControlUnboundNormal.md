---
name: GetControlUnboundNormal
kind: native
category: PAD
status: experimental
confidence: strong
---

# GetControlUnboundNormal

Samples the action value before the normalized reader clamps it.

```lua
GetControlUnboundNormal(controlGroup: integer, controlHash: Hash): number
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Observed literals include 2.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis. Observed literals include 0xA987235F (input_look_lr), 0xD2047988 (input_look_ud).

## Returns

Unitless action value before clamping. No fixed output interval has been established.

## Notes

Client only.

See also: GetControlHowLongAgo, IsUsingKeyboardAndMouse, StopControlShake

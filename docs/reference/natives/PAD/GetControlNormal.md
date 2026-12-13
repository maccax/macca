---
name: GetControlNormal
kind: native
category: PAD
status: experimental
confidence: verified
---

# GetControlNormal

Samples the current normalized value of an input action.

```lua
GetControlNormal(controlGroup: integer, controlHash: Hash): number
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Observed literals include 0, 2.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis. Observed literals include 0x8FD015D8 (input_move_up_only), 0xD27782E3 (input_move_down_only), 0xA987235F (input_look_lr), 0x4D8FB4C1 (input_move_lr), 0xD2047988 (input_look_ud).

## Returns

Unitless normalized strength from -1 to 1, with zero at rest for a centered axis.

## Notes

Client only.

See also: SetInputExclusive, GetControlHowLongAgo, GetControlUnboundNormal

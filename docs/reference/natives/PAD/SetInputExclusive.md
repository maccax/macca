---
name: SetInputExclusive
kind: native
category: PAD
status: experimental
confidence: strong
---

# SetInputExclusive

Requests exclusive input handling for one action.

```lua
SetInputExclusive(controlGroup: integer, controlHash: Hash): void
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Observed literals include 0.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis. Observed literals include 0xA987235F (input_look_lr), 0xD2047988 (input_look_ud), 0xE5840C9C.

## Returns

No return value.

## Notes

Client only.

See also: GetControlNormal, GetControlHowLongAgo, GetControlUnboundNormal

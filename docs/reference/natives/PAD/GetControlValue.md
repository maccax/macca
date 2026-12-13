---
name: GetControlValue
kind: native
category: PAD
status: experimental
confidence: verified
---

# GetControlValue

Converts the normalized action to an unsigned input value.

```lua
GetControlValue(controlGroup: integer, controlHash: Hash): uint32
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.

## Returns

Integer strength. For normalized input -1, 0 and 1, the results are 0, 127 and 254 respectively.

## Notes

Client only.

See also: EnableControlAction, IsControlJustReleased, IsControlReleased

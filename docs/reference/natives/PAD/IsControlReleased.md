---
name: IsControlReleased
kind: native
category: PAD
status: experimental
confidence: strong
---

# IsControlReleased

Tests the current released state of an input action.

```lua
IsControlReleased(controlGroup: integer, controlHash: Hash): boolean
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.

## Returns

True while the action is released.

## Notes

Client only.

See also: IsControlJustReleased, IsLookInverted, GetControlValue

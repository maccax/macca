---
name: IsControlJustReleased
kind: native
category: PAD
status: experimental
confidence: strong
---

# IsControlJustReleased

Tests the release transition of an input action.

```lua
IsControlJustReleased(controlGroup: integer, controlHash: Hash): boolean
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.

## Returns

True on the transition from pressed to released.

## Notes

Client only.

See also: GetControlValue, IsControlReleased, EnableControlAction

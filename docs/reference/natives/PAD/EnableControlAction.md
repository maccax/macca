---
name: EnableControlAction
kind: native
category: PAD
status: experimental
confidence: strong
---

# EnableControlAction

Enables the specified input action.

```lua
EnableControlAction(controlGroup: integer, controlHash: Hash): void
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.

## Returns

No return value.

## Notes

Client only.

See also: GetControlValue, IsControlJustReleased, IsControlReleased

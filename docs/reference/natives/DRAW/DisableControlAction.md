---
name: DisableControlAction
kind: native
category: DRAW
status: experimental
confidence: strong
---

# DisableControlAction

Suppresses an input action for the current frame.

```lua
DisableControlAction(controlGroup: integer, actionHash: Hash, disableRelatedActions: boolean): void
```

## Parameters

- `controlGroup` (integer): Input group identifier. Groups 0 and 2 occur in input queries. Observed value 0.
- `actionHash` (Hash): 32-bit identifier of the input action to query or bind.
- `disableRelatedActions` (boolean): True also suppresses related actions while disabling the selected action.

## Returns

No return value.

## Notes

Repeat on every frame while the effect is required.

See also: IsControlPressed, IsControlJustPressed, DisableAllControlActions

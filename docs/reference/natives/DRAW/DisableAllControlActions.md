---
name: DisableAllControlActions
kind: native
category: DRAW
status: experimental
confidence: strong
---

# DisableAllControlActions

Suppresses all input actions in a control group for the current frame.

```lua
DisableAllControlActions(controlGroup: integer): void
```

## Parameters

- `controlGroup` (integer): Input group identifier. Groups 0 and 2 occur in input queries.

## Returns

No return value.

## Notes

Repeat on every frame while the effect is required.

See also: IsControlPressed, IsControlJustPressed, DisableControlAction

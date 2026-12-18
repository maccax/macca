---
name: DisableAllControlActions
kind: native
category: PAD
status: stable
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

Client only. Called in a resource's menus on 18/12/2026 without error; its own effect was not checked apart. Alone, it does not stop the phone coming out behind a menu: SetInputExclusive does.

## Example

```lua
DisableAllControlActions(0) -- each frame
```

See also: IsControlPressed, IsControlJustPressed, DisableControlAction

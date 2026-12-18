---
name: DisableControlAction
kind: native
category: PAD
status: stable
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

Client only. Called in a resource's menus on 18/12/2026 without error; its own effect was not checked apart. Alone, it does not stop the phone coming out behind a menu: SetInputExclusive does.

## Example

```lua
DisableControlAction(2, `INPUT_PHONE`, true) -- each frame
```

See also: IsControlPressed, IsControlJustPressed, DisableAllControlActions

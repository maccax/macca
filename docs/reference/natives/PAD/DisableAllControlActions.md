---
name: DisableAllControlActions
kind: native
category: PAD
status: experimental
confidence: probable
---

# DisableAllControlActions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Its name is wrong: it does not cut the controls. It clears flags on a component of the player.

```lua
DisableAllControlActions(controlGroup: integer): void
```

## Parameters

- `controlGroup` (integer): The flags to clear, not a control group.

## Returns

No return value.

## Notes

Client only. On 19/12/2026, called every tick with a held key: the player keeps walking and the key is still read. Macca does not let scripts call it until its real name is known. Cut each control with DisableControlAction.

## Example

```lua
DisableAllControlActions(0) -- each frame
```

See also: DisableControlAction

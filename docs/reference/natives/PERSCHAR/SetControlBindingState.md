---
name: SetControlBindingState
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# SetControlBindingState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a change to a control binding state. Duration is not confirmed yet.

```lua
SetControlBindingState(controlGroup: integer, controlHash: Hash): void
```

## Parameters

- `controlGroup` (integer): Control group, 0 observed.
- `controlHash` (Hash): Control action key.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- controlGroup: control group, 0 observed
-- controlHash: control action key
SetControlBindingState(controlGroup, controlHash)
```

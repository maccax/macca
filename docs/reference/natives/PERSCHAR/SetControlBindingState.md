---
name: SetControlBindingState
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# SetControlBindingState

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetControlBindingState(0, controlHash)
```

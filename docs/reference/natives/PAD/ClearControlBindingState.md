---
name: ClearControlBindingState
kind: native
category: PAD
status: stable
confidence: strong
---

# ClearControlBindingState

Resolves a control in the selected input group and clears a pair of state words for its matching bindings. A binding with an absolute input magnitude of at least one millionth can also have a flag set. The duration is not confirmed yet.

```lua
ClearControlBindingState(controlGroup: integer, controlHash: Hash): void
```

## Parameters

- `controlGroup` (integer): Input group for the control, such as 0 or 2.
- `controlHash` (Hash): Hash of the control whose binding state should be cleared.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearControlBindingState(0, 'input_jump')
```

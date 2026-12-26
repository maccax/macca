---
name: UilogSetObjectiveStepState
kind: native
category: DATABINDING
status: stable
confidence: strong
---

# UilogSetObjectiveStepState

Changes the state of an existing objective step. An out-of-range index is ignored.

```lua
UilogSetObjectiveStepState(index: uint32, state: uint32): void
```

## Parameters

- `index` (uint32): Zero-based index below the entry count.
- `state` (uint32): State code, 0 and 2 observed, appearance not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UilogSetObjectiveStepState(0, 0)
```

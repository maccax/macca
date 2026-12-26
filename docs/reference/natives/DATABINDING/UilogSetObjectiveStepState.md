---
name: UilogSetObjectiveStepState
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# UilogSetObjectiveStepState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- index: zero-based index below the entry count
-- state: state code, 0 and 2 observed, appearance unconfirmed
UilogSetObjectiveStepState(index, state)
```

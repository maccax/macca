---
name: UilogSetObjectiveStepCount
kind: native
category: UILOG
status: stable
confidence: strong
---

# UilogSetObjectiveStepCount

Sets the number of steps for the displayed objective. Zero clears the list.

```lua
UilogSetObjectiveStepCount(count: integer): void
```

## Parameters

- `count` (integer): Requested step count, 0 and 5 observed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UilogSetObjectiveStepCount(0)
```

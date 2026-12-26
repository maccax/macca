---
name: UilogSetObjectiveStepCount
kind: native
category: UILOG
status: experimental
confidence: strong
---

# UilogSetObjectiveStepCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the number of steps for the displayed objective. Zero clears the list.

```lua
UilogSetObjectiveStepCount(count: integer): void
```

## Parameters

- `count` (integer): Requested step count, 0 and 5 observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- count: requested step count, 0 and 5 observed
UilogSetObjectiveStepCount(count)
```

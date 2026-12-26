---
name: ClearPedTasksWithOptions
kind: native
category: TASK
status: experimental
confidence: strong
---

# ClearPedTasksWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears ped tasks with extra cleanup controls.

```lua
ClearPedTasksWithOptions(ped: Ped, firstOption: boolean, secondOption: boolean, thirdOption: boolean, fourthOption: boolean): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `firstOption` (boolean): Controls part of the additional cleanup.
- `secondOption` (boolean): First switch passed to task clearing.
- `thirdOption` (boolean): Second switch, also controls a final reset.
- `fourthOption` (boolean): Enables additional processing after clearing.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPedTasksWithOptions(PlayerPedId(), true, true, true, true)
```

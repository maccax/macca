---
name: ClearPedTasksWithOptions
kind: native
category: TASK
status: stable
confidence: strong
---

# ClearPedTasksWithOptions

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedTasksWithOptions(PlayerPedId(), true, true, true, true)
```

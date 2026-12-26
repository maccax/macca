---
name: SetPedMinimumHealthState
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedMinimumHealthState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the lowest allowed severity of the ped's health state.

```lua
SetPedMinimumHealthState(ped: Ped, healthState: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `healthState` (integer): Health state from 0 to 6 in game order. States 5 and 6 mean dead or dying.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPedMinimumHealthState(ped, healthState)
```

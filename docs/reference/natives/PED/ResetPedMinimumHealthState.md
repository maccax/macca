---
name: ResetPedMinimumHealthState
kind: native
category: PED
status: stable
confidence: strong
---

# ResetPedMinimumHealthState

Resets the lower bound on allowed ped health states to zero.

```lua
ResetPedMinimumHealthState(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPedMinimumHealthState(PlayerPedId())
```

---
name: ResetPedMinimumHealthState
kind: native
category: PED
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
ResetPedMinimumHealthState(PlayerPedId())
```

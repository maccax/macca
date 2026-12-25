---
name: ResetPedDrunkness
kind: native
category: PED
status: experimental
confidence: strong
---

# ResetPedDrunkness

Disables drunkenness and resets its intensity to zero.

```lua
ResetPedDrunkness(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetPedDrunkness(PlayerPedId())
```

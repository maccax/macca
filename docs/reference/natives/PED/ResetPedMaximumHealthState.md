---
name: ResetPedMaximumHealthState
kind: native
category: PED
status: experimental
confidence: strong
---

# ResetPedMaximumHealthState

Restores the highest allowed health severity to 6.

```lua
ResetPedMaximumHealthState(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetPedMaximumHealthState(PlayerPedId())
```

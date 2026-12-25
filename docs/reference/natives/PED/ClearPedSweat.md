---
name: ClearPedSweat
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedSweat

Resets stored sweat to zero and preserves the override setting.

```lua
ClearPedSweat(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPedSweat(PlayerPedId())
```

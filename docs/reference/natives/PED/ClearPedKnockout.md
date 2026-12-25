---
name: ClearPedKnockout
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedKnockout

Requests recovery from a knockout. Full health is not guaranteed.

```lua
ClearPedKnockout(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPedKnockout(PlayerPedId())
```

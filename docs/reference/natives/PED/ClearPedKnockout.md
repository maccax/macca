---
name: ClearPedKnockout
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedKnockout(PlayerPedId())
```

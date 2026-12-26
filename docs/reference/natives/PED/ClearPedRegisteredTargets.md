---
name: ClearPedRegisteredTargets
kind: native
category: PED
status: stable
confidence: strong
---

# ClearPedRegisteredTargets

Clears the ped's registered target list.

```lua
ClearPedRegisteredTargets(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedRegisteredTargets(PlayerPedId())
```

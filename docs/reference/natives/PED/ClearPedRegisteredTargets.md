---
name: ClearPedRegisteredTargets
kind: native
category: PED
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPedRegisteredTargets(PlayerPedId())
```

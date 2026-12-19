---
name: FindEntityLootingPed
kind: native
category: ENTITY
status: stable
confidence: strong
---

# FindEntityLootingPed

Returns the entity associated with looting the ped, or 0 if unavailable.

```lua
FindEntityLootingPed(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Handle of the ped being inspected.

## Returns

The entity associated with looting the ped, or 0 if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(FindEntityLootingPed(PlayerPedId()))
```

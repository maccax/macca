---
name: FindEntityLootingPed
kind: native
category: ENTITY
status: experimental
confidence: probable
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

Experimental client call.

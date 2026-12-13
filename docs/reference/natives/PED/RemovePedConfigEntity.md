---
name: RemovePedConfigEntity
kind: native
category: PED
status: experimental
confidence: strong
---

# RemovePedConfigEntity

Removes an entity from the character's configuration collection and compacts the remaining entries.

```lua
RemovePedConfigEntity(ped: Ped, entity: Entity): void
```

## Parameters

- `ped` (Ped): Live character reference.
- `entity` (Entity): World entity reference.

## Returns

No return value.

## Notes

Experimental client call.

See also: AddPedConfigEntity

---
name: SetMaterialVectorForEntity
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetMaterialVectorForEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets a 16-byte value on an entity material parameter. Its components depend on the parameter.

```lua
SetMaterialVectorForEntity(entity: Entity, materialSlot: integer, materialId: integer, value: bytes[16]): void
```

## Parameters

- `entity` (Entity): Valid world entity.
- `materialSlot` (integer): Local slot from 0 to 5.
- `materialId` (integer): Material parameter ID.
- `value` (bytes[16]): Sixteen bytes passed by value. Exact format not confirmed yet.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetMaterialVectorForEntity(entity, materialSlot, materialId, value)
```

---
name: SetMaterialFillLevelForEntity
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetMaterialFillLevelForEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes the fill level of a material on the entity.

```lua
SetMaterialFillLevelForEntity(entity: Entity, materialSlot: integer, materialId: integer, fillLevel: number): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `materialSlot` (integer): Selects a model component slot. Valid indices depend on the model.
- `materialId` (integer): Material selector for the chosen component.
- `fillLevel` (number): Level to apply. Its scale and accepted range are not confirmed yet.

## Returns

No return value.

## Notes

Experimental client call.

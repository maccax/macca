---
name: GetEntityModel
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityModel

Returns the entity’s full 64-bit model identifier.

```lua
GetEntityModel(entity: Entity): int64
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The entity’s full 64-bit model identifier.

## Notes

Client only. Preserve all 64 bits when passing this model identity on. A catalogue lookup uses a separate 32-bit key.

## Example

```lua
print(GetEntityModel(PlayerPedId()))
```

See also: GetModelCatalog, GetEntityType

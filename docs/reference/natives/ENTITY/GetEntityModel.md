---
name: GetEntityModel
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityModel

Returns the entity's full 64-bit model identifier.

```lua
GetEntityModel(entity: Entity): Model
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The model's hash, like GetHashKey: `GetEntityModel(entity) == GetHashKey('akane')`. A model without a known name gives its 64-bit identity as text ('0x...'). 0 without an entity.

## Notes

Client and server. Pass the result as it is to the natives that take a model.

## Example

```lua
print(GetEntityModel(PlayerPedId()))
```

See also: GetModelCatalog, GetEntityType

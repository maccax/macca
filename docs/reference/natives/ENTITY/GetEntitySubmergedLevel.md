---
name: GetEntitySubmergedLevel
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntitySubmergedLevel

Reads how far a dynamic entity is submerged.

```lua
GetEntitySubmergedLevel(entity: Entity): number
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

Submersion level. A missing entity gives 0. A value of 1 is used in the full-submersion check.

## Notes

Client only. The interpolation and bounds between the observed endpoints are not confirmed yet.

## Example

```lua
print(GetEntitySubmergedLevel(PlayerPedId()))
```

See also: IsEntityInWater, GetEntityHeightAboveGround

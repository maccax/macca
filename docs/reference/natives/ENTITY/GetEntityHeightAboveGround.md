---
name: GetEntityHeightAboveGround
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityHeightAboveGround

Returns the vertical distance between the entity and the reference surface, in world units.

```lua
GetEntityHeightAboveGround(entity: Entity, heightOption: boolean = false): number
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `heightOption` (boolean): true considers an additional reference height, possibly the water surface.

## Returns

The vertical distance between the entity and the reference surface, in world units.

## Notes

Client only.

## Example

```lua
local ped = PlayerPedId()
print(GetEntityHeightAboveGround(ped, false), GetEntityHeightAboveGround(ped, true))
```

See also: GetEntitySubmergedLevel, IsEntityInWater

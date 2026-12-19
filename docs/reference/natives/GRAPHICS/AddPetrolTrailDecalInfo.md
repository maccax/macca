---
name: AddPetrolTrailDecalInfo
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AddPetrolTrailDecalInfo

Adds a point to the current petrol decal trail.

```lua
AddPetrolTrailDecalInfo(position: vector3, trailValue: number): void
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `trailValue` (number): Point opacity multiplier applied to the trail alpha channel.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPetrolTrailDecalInfo(GetEntityCoords(PlayerPedId()), 1.0)
```

See also: EndPetrolTrailDecals, StartPetrolTrailDecals

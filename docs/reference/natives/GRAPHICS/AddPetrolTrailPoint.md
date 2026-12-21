---
name: AddPetrolTrailPoint
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# AddPetrolTrailPoint

Adds a point to the current petrol trail and scales the mark's opacity.

```lua
AddPetrolTrailPoint(position: vector3, trailValue: number): void
```

## Parameters

- `position` (vector3): World position.
- `trailValue` (number): Multiplier applied to the opacity component.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPetrolTrailPoint(GetEntityCoords(PlayerPedId()), 1.0)
```

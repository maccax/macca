---
name: StartPetrolTrailDecals
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# StartPetrolTrailDecals

Begins a sequence of petrol trail decals.

```lua
StartPetrolTrailDecals(trailType: integer, trailValue: number): void
```

## Parameters

- `trailType` (integer): Identifier used to find the petrol trail decal definition.
- `trailValue` (number): Scalar stored for the petrol trail. Its scale is unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StartPetrolTrailDecals(0, 1.0)
```

See also: AddPetrolTrailDecalInfo, EndPetrolTrailDecals

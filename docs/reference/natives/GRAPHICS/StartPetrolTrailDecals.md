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
StartPetrolTrailDecals(trailType: Hash, width: number): void
```

## Parameters

- `trailType` (Hash): What is spilled, by its name or its hash: 'petrol', 'petrol_can', 'oil', 'water', 'blood', 'mud', 'paint', 'beer', 'moonshine', 'snow', 'sand', 'sugar', 'grain', 'flour', 'gunpowder', 'acid', 'puddle', and seven more whose name is not known (values.md). Any other value starts nothing.
- `width` (number): One number kept for the whole trail; most likely its width, in metres.

## Returns

No return value.

## Notes

Client only. One trail at a time: start it, give its points with AddPetrolTrailDecalInfo, then EndPetrolTrailDecals. The colour comes from the type. The types were read in the game on 21/12/2026; the trail itself was not tried yet.

## Example

```lua
StartPetrolTrailDecals('paint', 0.5)
for k = 0, 10 do AddPetrolTrailDecalInfo(GetEntityCoords(PlayerPedId()) + vector3(0, k * 0.5, -1.0), 1.0) end
EndPetrolTrailDecals()
```

See also: AddPetrolTrailDecalInfo, EndPetrolTrailDecals

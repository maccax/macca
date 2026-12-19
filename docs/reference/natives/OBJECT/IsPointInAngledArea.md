---
name: IsPointInAngledArea
kind: native
category: OBJECT
status: stable
confidence: verified
---

# IsPointInAngledArea

Tests whether the point lies inside the angled area.

```lua
IsPointInAngledArea(position: vector3, startPoint: vector3, endPoint: vector3, width: number, areaOption: boolean = false, includeZ: boolean): boolean
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `width` (number): Nonnegative distance in metres.
- `areaOption` (boolean): Additional area-test switch. The debug display effect is unverified. Observed values (0).
- `includeZ` (boolean): True includes height in the area check. False selects the planar variant. Observed values (1).

## Returns

True if the point lies inside the angled area.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPointInAngledArea(GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()), 1.0))
```

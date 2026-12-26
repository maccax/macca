---
name: IsAreaOccupied
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# IsAreaOccupied

Checks whether a box contains an entity matching the filters. One entity can be excluded.

```lua
IsAreaOccupied(lowerCorner: vector3, upperCorner: vector3, filterA: boolean, checkVehicles: boolean, checkPeds: boolean, filterD: boolean, filterE: boolean, ignoreEntity: Entity, filterF: boolean): boolean
```

## Parameters

- `lowerCorner` (vector3): Lower corner of the box on each axis.
- `upperCorner` (vector3): Upper corner of the box on each axis.
- `filterA` (boolean): First occupancy filter, meaning not confirmed yet.
- `checkVehicles` (boolean): Likely includes vehicles. Test separately.
- `checkPeds` (boolean): Likely includes peds. Test separately.
- `filterD` (boolean): Fourth search filter, meaning unknown.
- `filterE` (boolean): Fifth search filter, meaning unknown.
- `ignoreEntity` (Entity): Entity to exclude from the query or an empty handle.
- `filterF` (boolean): Final option shared by the occupancy checks.

## Returns

Checks whether a box contains an entity matching the filters. One entity can be excluded.

## Notes

Client only. Checked in game on 21 and 22/12/2026: true with a ped or a vehicle inside the box, false when the box is empty or when the only one inside is ignoreEntity. The meaning of the four filters is not known: pass false.

## Example

```lua
-- Is the place in front of the garage free?
local place, size = vector3(-2036.0, -5684.0, 3.0), vector3(2.5, 2.5, 2.0)
if not IsAreaOccupied(place - size, place + size, false, true, true, false, false, 0, false) then
    print('free')
end
```

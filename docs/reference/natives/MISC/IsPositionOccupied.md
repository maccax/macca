---
name: IsPositionOccupied
kind: native
category: MISC
status: stable
confidence: strong
---

# IsPositionOccupied

Tells whether a vehicle or a ped already stands at a place.

```lua
IsPositionOccupied(position: vector3, radius: number, filterA: boolean = false, checkVehicles: boolean = false, checkPeds: boolean = false, filterD: boolean = false, filterE: boolean = false, ignoreEntity: Entity, filterF: boolean = false): boolean
```

## Parameters

- `position` (vector3): Center of the query volume in world coordinates.
- `radius` (number): Use a positive radius in world units. It applies to all three axes.
- `filterA` (boolean, false by default): Enables the first search category. Its contents are not confirmed yet.
- `checkVehicles` (boolean, false by default): Includes vehicles in the search.
- `checkPeds` (boolean, false by default): Includes peds in the search.
- `filterD` (boolean, false by default): Enables a fourth category whose contents are not confirmed yet.
- `filterE` (boolean, false by default): True searches additional groups without changing categories. It adds nothing when filterA is true.
- `ignoreEntity` (Entity): Excludes this entity if found. Zero excludes no valid entity.
- `filterF` (boolean, false by default): true leaves out two kinds of characters, still without a name.

## Returns

true as soon as an entity looked for occupies the area; always false when no category is asked for.

## Notes

Client only. Seen in game on 19/12/2026.

## Example

```lua
local me = PlayerPedId()
local spot = GetEntityCoords(me) + vector3(3.0, 0.0, 0.0)
if not IsPositionOccupied(spot, 2.0, false, true, true, false, false, me, false) then print('free') end
```

See also: GetClosestVehicle

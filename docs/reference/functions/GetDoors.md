---
name: GetDoors
kind: function
category: OBJECT
status: stable
confidence: verified
---

# GetDoors

Gives the doors of the map around a point: 3,187 of the 3,570, those whose place is known.

```lua
GetDoors(coords: vector3, radius?: number): DoorEntry[]
```

## Parameters

- `coords` (vector3): The point to search around.
- `radius` (number): How far from it, in metres: 50 without it, 1000 at most.

## Returns

Array starting at 1, the closest first. Each entry has hash (to give to SetDoorLocked), coords (vector3), kind (inside, outside, garage, sliding or barrier), pair (the hash of the other leaf, or nil) and layer (the layer of the map that brings it, to give to RequestIpl; nil: the door is always there).

## Notes

Client and server. 234 doors come with a layer of the map, and some layers are already in place when the game starts: [map-layers.md](../map-layers.md) has them all. The list comes from the data of the game: asking it takes none of the places the game keeps for doors.

## Example

```lua
-- server: lock everything within 30 metres of the bank
for _, door in ipairs(GetDoors(vector3(1703.7, 61.7, 2.4), 30.0)) do
    SetDoorLocked(door.hash, true)
end
```

See also: IsDoorLocked, SetDoorLocked, SetDoorOpen, RequestIpl

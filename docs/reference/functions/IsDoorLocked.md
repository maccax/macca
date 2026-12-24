---
name: IsDoorLocked
kind: function
category: OBJECT
status: stable
confidence: verified
---

# IsDoorLocked

Says whether a door of the map is locked.

```lua
IsDoorLocked(door: Hash): boolean
```

## Parameters

- `door` (Hash): The door: [doors.md](../doors.md) has the 3,570 of the map, and GetDoors those around a place.

## Returns

true if a script locked it, or, on a client, if the game locks it by itself and the player is near. false otherwise.

## Notes

Client and server. The server knows the doors its scripts have set, not those the game locks by itself.

## Example

```lua
-- client: what the door in front of me says
local door = GetDoors(GetEntityCoords(PlayerPedId()), 3.0)[1]
if door then print(IsDoorLocked(door.hash) and 'locked' or 'open') end
```

See also: GetDoors, SetDoorLocked

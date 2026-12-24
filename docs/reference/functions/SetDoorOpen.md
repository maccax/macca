---
name: SetDoorOpen
kind: function
category: OBJECT
status: stable
confidence: verified
---

# SetDoorOpen

Opens a door of the map by as much as you say, and frees it if it was locked: a barrier, the shutter of a garage, a vault left open.

```lua
SetDoorOpen(door: Hash, ratio: number?, alone: boolean = false): void
```

## Parameters

- `door` (Hash): The door: [doors.md](../doors.md) has the 3,570 of the map, and GetDoors those around a place.
- `ratio` (number?): 1.0: wide open. 0.5: half open. 0.0: closed, not locked. -1.0: wide open on the other side. nil: it goes back to the game.
- `alone` (boolean): true: only this leaf. Without it, the other leaf of the same entrance follows.

## Notes

Client and server, like SetDoorLocked: the last of the two wins. A door seen for the first time is already open; one that changes in front of the player swings.

## Example

```lua
-- server: the barrier rises for ten seconds
local barrier = 0x6FCEAE8A
SetDoorOpen(barrier, 1.0)
SetTimeout(10000, function() SetDoorOpen(barrier, 0.0) end)
```

See also: GetDoors, SetDoorLocked

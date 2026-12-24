---
name: DoorSystemGetIsLocked
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DoorSystemGetIsLocked

Says whether a door is locked.

```lua
DoorSystemGetIsLocked(doorId: int64): boolean
```

## Parameters

- `doorId` (int64): The door, as GetDoorIdFromHash gives it.

## Returns

true if the door is locked, by a script or by the game itself.

## Notes

Client only. Seen in game on 24/12/2026. Some doors of the game are locked from the start. Each door asked for keeps one of the places of the game: SetDoorLocked does it all for you, for every player, and gives the place back.

## Example

```lua
-- client
print(DoorSystemGetIsLocked(GetDoorIdFromHash(0x0001776E)))
```

See also: DoorSystemSetDoorState, IsDoorLocked

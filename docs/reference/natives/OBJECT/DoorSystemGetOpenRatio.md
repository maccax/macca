---
name: DoorSystemGetOpenRatio
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DoorSystemGetOpenRatio

Gives how far a door is open.

```lua
DoorSystemGetOpenRatio(doorId: int64): number
```

## Parameters

- `doorId` (int64): The door, as GetDoorIdFromHash gives it.

## Returns

From -1.0 (wide open on one side) to 1.0 (on the other); close to 0.0 when closed.

## Notes

Client only. Seen in game on 24/12/2026. Each door asked for keeps one of the places of the game: SetDoorLocked does it all for you, for every player, and gives the place back.

## Example

```lua
-- client
print(DoorSystemGetOpenRatio(GetDoorIdFromHash(0x0001776E)))
```

See also: DoorSystemSetOpenRatio, IsDoorClosed

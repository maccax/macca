---
name: DoorSystemGetIsRestricted
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DoorSystemGetIsRestricted

Says whether a door keeps someone out.

```lua
DoorSystemGetIsRestricted(doorId: int64): boolean
```

## Parameters

- `doorId` (int64): The door, as GetDoorIdFromHash gives it.

## Returns

true if one of the settings that keep someone out is set: the lock, or one of those that stop only a part of the peds.

## Notes

Client only. Seen in game on 24/12/2026. The settings 6, 7, 10, 11 and 12 answer true without stopping the player. Each door asked for keeps one of the places of the game: SetDoorLocked does it all for you, for every player, and gives the place back.

## Example

```lua
-- client
print(DoorSystemGetIsRestricted(GetDoorIdFromHash(0x0001776E)))
```

See also: DoorSystemGetIsLocked

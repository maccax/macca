---
name: DoorSystemForceShut
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DoorSystemForceShut

Shuts a door at once.

```lua
DoorSystemForceShut(doorId: int64, option: boolean, mode: uint32): void
```

## Parameters

- `doorId` (int64): The door, as GetDoorIdFromHash gives it.
- `option` (boolean): false in the game.
- `mode` (uint32): 0 in the game.

## Notes

Client only. Seen in game on 24/12/2026. Each door asked for keeps one of the places of the game: SetDoorLocked does it all for you, for every player, and gives the place back.

## Example

```lua
-- client
DoorSystemForceShut(GetDoorIdFromHash(0x0001776E), false, 0)
```

See also: DoorSystemSetOpenRatio, IsDoorClosed

---
name: DoorSystemSetOpenRatio
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DoorSystemSetOpenRatio

Opens or closes a door by as much as you say. A locked door does not move.

```lua
DoorSystemSetOpenRatio(doorId: int64, ratio: number, immediately: boolean, mode: uint32): void
```

## Parameters

- `doorId` (int64): The door, as GetDoorIdFromHash gives it.
- `ratio` (number): 1.0: wide open. 0.5: half open. 0.0: closed. -1.0: wide open on the other side.
- `immediately` (boolean): true: at once. false: the door swings.
- `mode` (uint32): 0 or 2 in the game.

## Notes

Client only. Seen in game on 24/12/2026. Each door asked for keeps one of the places of the game: SetDoorLocked does it all for you, for every player, and gives the place back.

## Example

```lua
-- client: half open
DoorSystemSetOpenRatio(GetDoorIdFromHash(0x0001776E), 0.5, true, 0)
```

See also: DoorSystemGetOpenRatio, SetDoorOpen

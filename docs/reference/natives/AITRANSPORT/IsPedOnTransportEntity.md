---
name: IsPedOnTransportEntity
kind: native
category: AITRANSPORT
status: stable
confidence: strong
---

# IsPedOnTransportEntity

Checks whether the ped is currently on the specified transport.

```lua
IsPedOnTransportEntity(ped: Ped, transport: Entity): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `transport` (Entity): Live transport entity whose seats or configuration are being used.

## Returns

True when the ped is on the specified transport.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local function isOnBoard(transport)
    return IsPedOnTransportEntity(PlayerPedId(), transport)
end
```

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsTransportSeatOccupied

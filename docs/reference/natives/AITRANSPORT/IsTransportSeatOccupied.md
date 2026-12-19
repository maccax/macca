---
name: IsTransportSeatOccupied
kind: native
category: AITRANSPORT
status: stable
confidence: strong
---

# IsTransportSeatOccupied

Checks whether a transport seat is occupied. The special selector -2 performs an aggregate occupancy check.

```lua
IsTransportSeatOccupied(transport: Entity, seatIndex: integer): boolean
```

## Parameters

- `transport` (Entity): Live transport entity whose seats or configuration are being used.
- `seatIndex` (integer): Seat selector for this transport. -1 maps to its first internal seat, 0 to its second. Valid seats depend on the model.

## Returns

True when the selected occupancy test passes.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsTransportSeatOccupied(PlayerPedId(), 0))
```

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity

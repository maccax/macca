---
name: GetPedInTransportSeat
kind: native
category: AITRANSPORT
status: stable
confidence: strong
---

# GetPedInTransportSeat

Looks up the ped occupying the selected transport seat.

```lua
GetPedInTransportSeat(transport: Entity, seatIndex: integer): Ped
```

## Parameters

- `transport` (Entity): Live transport entity whose seats or configuration are being used.
- `seatIndex` (integer): Seat selector for this transport. -1 maps to its first internal seat, 0 to its second. Valid seats depend on the model.

## Returns

Occupant ped handle, or 0 for an empty or invalid seat.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedInTransportSeat(PlayerPedId(), 0))
```

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, SetPedOffTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity, IsTransportSeatOccupied

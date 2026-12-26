---
name: SetPedOffTransportSeat
kind: native
category: AITRANSPORT
status: stable
confidence: strong
---

# SetPedOffTransportSeat

Removes the ped from its transport seat with the supplied detachment option.

```lua
SetPedOffTransportSeat(ped: Ped, detachMode: integer): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `detachMode` (integer): Seat removal option passed to the movement system. The domain is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedOffTransportSeat(PlayerPedId(), 0)
```

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity, IsTransportSeatOccupied

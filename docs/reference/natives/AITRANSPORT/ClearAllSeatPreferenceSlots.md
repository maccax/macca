---
name: ClearAllSeatPreferenceSlots
kind: native
category: AITRANSPORT
status: stable
confidence: strong
---

# ClearAllSeatPreferenceSlots

Clears all transport seat preferences registered for the ped.

```lua
ClearAllSeatPreferenceSlots(ped: Ped): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearAllSeatPreferenceSlots(PlayerPedId())
```

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, IsPedOnTransportEntity, IsTransportSeatOccupied

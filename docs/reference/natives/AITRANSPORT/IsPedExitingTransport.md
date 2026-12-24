---
name: IsPedExitingTransport
kind: native
category: AITRANSPORT
status: stable
confidence: strong
---

# IsPedExitingTransport

Checks the ped's exit task state after validating the ped and transport.

```lua
IsPedExitingTransport(ped: Ped, transport: Entity): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `transport` (Entity): Live transport entity whose seats or configuration are being used.

## Returns

True when the checked exit-task state is active.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function isGettingOff(transport)
    return IsPedExitingTransport(PlayerPedId(), transport)
end
```

See also: IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity, IsTransportSeatOccupied

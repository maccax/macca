---
name: SetPedUseTransportSeatPreference
kind: native
category: AITRANSPORT
status: stable
confidence: strong
---

# SetPedUseTransportSeatPreference

Sets a ped's transport and seat preference in one of three preference slots.

```lua
SetPedUseTransportSeatPreference(ped: Ped, transport: Entity, preferenceSlot: integer, preferenceFlags: uint32, preferredSeat: integer): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `transport` (Entity): Live transport entity whose seats or configuration are being used.
- `preferenceSlot` (integer): Preference storage slot. Only 0, 1 and 2 are accepted. Examples: 0.
- `preferenceFlags` (uint32): Seat preference bit mask. Bit 2 interacts with bits 3 and 4 when a transport is missing. Individual behaviours are not confirmed yet.
- `preferredSeat` (integer): Requested seat selector. -2, -1 and 0 occur. The code adds one before storing it. Examples: 0xFFFFFFFE, 0xFFFFFFFF, 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function preferSeat(ped, transport, seat)
    SetPedUseTransportSeatPreference(ped, transport, 0, 0, seat)
end
```

See also: IsPedExitingTransport, IsPedEnteringTransport, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity, IsTransportSeatOccupied

---
name: UnreserveAmbientPeds
kind: native
category: PED
status: stable
confidence: strong
---

# UnreserveAmbientPeds

Releases part of the current script's ambient-ped reservation.

```lua
UnreserveAmbientPeds(count: integer): void
```

## Parameters

- `count` (integer): Positive number to release, at most the number currently reserved by the same game script. Observed values include 1, 2.

## Returns

No return value.

## Notes

Client only. Requires an active game script VM and its owning program. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReserveAmbientPedsTotal(2)
-- Once they are no longer needed:
UnreserveAmbientPeds(2)
```

See also: GetNumReservedAmbientPedsDesired, ReserveAmbientPeds, ReserveAmbientPedsTotal, AreAllAmbientPedReservationsReady, GetNumReservedAmbientPedsReady

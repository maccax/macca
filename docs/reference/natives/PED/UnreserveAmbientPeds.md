---
name: UnreserveAmbientPeds
kind: native
category: PED
status: experimental
confidence: strong
---

# UnreserveAmbientPeds

Releases part of the current script’s ambient-ped reservation.

```lua
UnreserveAmbientPeds(count: integer): void
```

## Parameters

- `count` (integer): Positive number to release, at most the number currently reserved by the same game script. Observed values include 1, 2.

## Returns

No return value.

## Notes

Requires an active game script VM and its owning program.

See also: GetNumReservedAmbientPedsDesired, ReserveAmbientPeds, ReserveAmbientPedsTotal, AreAllAmbientPedReservationsReady, GetNumReservedAmbientPedsReady

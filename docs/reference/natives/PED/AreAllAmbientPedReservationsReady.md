---
name: AreAllAmbientPedReservationsReady
kind: native
category: PED
status: experimental
confidence: strong
---

# AreAllAmbientPedReservationsReady

Checks whether the current ambient-ped reservations are ready.

```lua
AreAllAmbientPedReservationsReady(): boolean
```

## Returns

true if the current ambient-ped reservations are ready, otherwise false.

## Notes

Requires an active game script VM and its owning program.

See also: UnreserveAmbientPeds, GetNumReservedAmbientPedsDesired, ReserveAmbientPeds, ReserveAmbientPedsTotal, GetNumReservedAmbientPedsReady

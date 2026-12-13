---
name: GetNumReservedAmbientPedsReady
kind: native
category: PED
status: experimental
confidence: strong
---

# GetNumReservedAmbientPedsReady

Reads the number of reserved ambient peds currently ready.

```lua
GetNumReservedAmbientPedsReady(): uint32
```

## Returns

Number of reserved ambient peds currently ready.

## Notes

Requires an active game script VM and its owning program.

See also: UnreserveAmbientPeds, GetNumReservedAmbientPedsDesired, ReserveAmbientPeds, ReserveAmbientPedsTotal, AreAllAmbientPedReservationsReady

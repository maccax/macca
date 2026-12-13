---
name: GetNumReservedAmbientPedsDesired
kind: native
category: PED
status: experimental
confidence: strong
---

# GetNumReservedAmbientPedsDesired

Reads the number of ambient peds requested by the current game script.

```lua
GetNumReservedAmbientPedsDesired(): uint32
```

## Returns

Requested number of ambient peds for the current script, 0 to 255.

## Notes

Requires an active game script VM and its owning program.

See also: UnreserveAmbientPeds, ReserveAmbientPeds, ReserveAmbientPedsTotal, AreAllAmbientPedReservationsReady, GetNumReservedAmbientPedsReady

---
name: ReserveAmbientPeds
kind: native
category: PED
status: experimental
confidence: strong
---

# ReserveAmbientPeds

Raises the current script’s ambient-ped reservation to the requested total.

```lua
ReserveAmbientPeds(count: integer): void
```

## Parameters

- `count` (integer): Requested total, measured in peds. A request below the current reservation leaves the reservation unchanged. The stored count is one byte. Observed values include 1.

## Returns

No return value.

## Notes

Requires an active game script VM and its owning program.

See also: UnreserveAmbientPeds, GetNumReservedAmbientPedsDesired, ReserveAmbientPedsTotal, AreAllAmbientPedReservationsReady, GetNumReservedAmbientPedsReady

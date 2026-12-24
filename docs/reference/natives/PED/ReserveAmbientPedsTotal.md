---
name: ReserveAmbientPedsTotal
kind: native
category: PED
status: stable
confidence: strong
---

# ReserveAmbientPedsTotal

Adds a positive count to the script's current ambient-ped reservation.

```lua
ReserveAmbientPedsTotal(count: integer): void
```

## Parameters

- `count` (integer): Positive number of peds to add to the current reservation. Keep the new total within its byte-sized count. Observed values include 1, 2.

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

See also: UnreserveAmbientPeds, GetNumReservedAmbientPedsDesired, ReserveAmbientPeds, AreAllAmbientPedReservationsReady, GetNumReservedAmbientPedsReady

---
name: ReserveAmbientPeds
kind: native
category: PED
status: stable
confidence: strong
---

# ReserveAmbientPeds

Raises the current script's ambient-ped reservation to the requested total.

```lua
ReserveAmbientPeds(count: integer): void
```

## Parameters

- `count` (integer): Requested total, measured in peds. A request below the current reservation leaves the reservation unchanged. The stored count is one byte. Observed values include 1.

## Returns

No return value.

## Notes

Client only. Requires an active game script VM and its owning program. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReserveAmbientPeds(0)
```

See also: UnreserveAmbientPeds, GetNumReservedAmbientPedsDesired, ReserveAmbientPedsTotal, AreAllAmbientPedReservationsReady, GetNumReservedAmbientPedsReady

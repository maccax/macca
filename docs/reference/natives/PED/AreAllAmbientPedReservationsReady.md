---
name: AreAllAmbientPedReservationsReady
kind: native
category: PED
status: stable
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

Client only. Requires an active game script VM and its owning program. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AreAllAmbientPedReservationsReady())
```

See also: UnreserveAmbientPeds, GetNumReservedAmbientPedsDesired, ReserveAmbientPeds, ReserveAmbientPedsTotal, GetNumReservedAmbientPedsReady

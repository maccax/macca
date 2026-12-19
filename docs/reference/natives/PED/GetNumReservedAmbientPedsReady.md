---
name: GetNumReservedAmbientPedsReady
kind: native
category: PED
status: stable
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

Client only. Requires an active game script VM and its owning program. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNumReservedAmbientPedsReady())
```

See also: UnreserveAmbientPeds, GetNumReservedAmbientPedsDesired, ReserveAmbientPeds, ReserveAmbientPedsTotal, AreAllAmbientPedReservationsReady

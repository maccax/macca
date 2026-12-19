---
name: GetNumReservedAmbientPedsDesired
kind: native
category: PED
status: stable
confidence: strong
---

# GetNumReservedAmbientPedsDesired

Reads the number of ambient peds requested by the current game script.

```lua
GetNumReservedAmbientPedsDesired(): uint32
```

## Returns

Requested number of ambient peds for the current script, 0-255.

## Notes

Client only. Requires an active game script VM and its owning program. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNumReservedAmbientPedsDesired())
```

See also: UnreserveAmbientPeds, ReserveAmbientPeds, ReserveAmbientPedsTotal, AreAllAmbientPedReservationsReady, GetNumReservedAmbientPedsReady

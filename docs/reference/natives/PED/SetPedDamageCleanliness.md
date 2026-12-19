---
name: SetPedDamageCleanliness
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedDamageCleanliness

Sets the cleanliness rating associated with damage on the ped.

```lua
SetPedDamageCleanliness(ped: Ped, cleanliness: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `cleanliness` (integer): Damage cleanliness classification from 0 to 3 inclusive. The class labels remain unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDamageCleanliness(PlayerPedId(), 0)
```

See also: SetLootingFlag

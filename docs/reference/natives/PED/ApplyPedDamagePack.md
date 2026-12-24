---
name: ApplyPedDamagePack
kind: native
category: PED
status: stable
confidence: strong
---

# ApplyPedDamagePack

Applies a named damage appearance pack to the ped.

```lua
ApplyPedDamagePack(ped: Ped, damagePackHash: Hash, damage: number, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `damagePackHash` (Hash): One of the four sets of marks of the game, by its number: 0x40149AAE, 0x4FD8E7BF, 0xE792CBAE or 0xD7D636E5. None has a known name.
- `damage` (number): Damage amount associated with this operation. The scale is unconfirmed. Observed values include 0.
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale. Observed values include 1, 0.7.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyPedDamagePack(PlayerPedId(), 0x40149AAE, 0.0, 1.0)
```

See also: DoesEntityExist, IsEntityAPed

---
name: ApplyPedDamagePack
kind: native
category: PED
status: experimental
confidence: strong
---

# ApplyPedDamagePack

Applies a named damage appearance pack to the ped.

```lua
ApplyPedDamagePack(ped: Ped, damagePackHash: Hash, damage: number, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `damagePackHash` (Hash): Identifier of a damage appearance pack. Observed values include 0x40149AAE, 0x4FD8E7BF, 0xE792CBAE, 0xD7D636E5.
- `damage` (number): Damage amount associated with this operation. The scale is unconfirmed. Observed values include 0.
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale. Observed values include 1, 0.7.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed

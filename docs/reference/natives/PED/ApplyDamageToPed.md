---
name: ApplyDamageToPed
kind: native
category: PED
status: experimental
confidence: probable
---

# ApplyDamageToPed

Applies damage to a ped with a source and damage classification.

```lua
ApplyDamageToPed(ped: Ped, damagePoints: integer, boneId: integer, entity: Entity, damageOption: boolean, damageId: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `damagePoints` (integer): Damage amount in whole health points.
- `boneId` (integer): Bone identifier, or −1 for the branch that does not select a specific bone. Observed values include 64744, -1.
- `entity` (Entity): Entity attributed as the source of damage.
- `damageOption` (boolean): Additional damage switch. The effect of each state is unresolved. Observed values include true.
- `damageId` (integer): Optional damage classification. A negative value bypasses assignment. Observed values include 1285486694.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed

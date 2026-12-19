---
name: SetTotalPedDamageFromAi
kind: native
category: PED
status: stable
confidence: strong
---

# SetTotalPedDamageFromAi

Sets the ped's total damage value attributed to AI.

```lua
SetTotalPedDamageFromAi(ped: Ped, damage: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `damage` (number): Damage amount associated with this operation. The scale is unconfirmed. Observed values include 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTotalPedDamageFromAi(PlayerPedId(), 1.0)
```

See also: GetTotalPedDamageFromAi

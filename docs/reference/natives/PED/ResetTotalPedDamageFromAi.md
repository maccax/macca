---
name: ResetTotalPedDamageFromAi
kind: native
category: PED
status: stable
confidence: strong
---

# ResetTotalPedDamageFromAi

Restores the damage multiplier from AI characters to one.

```lua
ResetTotalPedDamageFromAi(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetTotalPedDamageFromAi(PlayerPedId())
```

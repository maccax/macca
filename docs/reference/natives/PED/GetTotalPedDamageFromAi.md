---
name: GetTotalPedDamageFromAi
kind: native
category: PED
status: stable
confidence: strong
---

# GetTotalPedDamageFromAi

Reads the ped's total damage value attributed to AI.

```lua
GetTotalPedDamageFromAi(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's total damage value attributed to AI.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTotalPedDamageFromAi(PlayerPedId()))
```

See also: SetTotalPedDamageFromAi

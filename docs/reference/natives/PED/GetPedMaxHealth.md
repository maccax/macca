---
name: GetPedMaxHealth
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedMaxHealth

Reads the ped's maximum health in whole health points. A ped that does not exist yields zero.

```lua
GetPedMaxHealth(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Maximum health rounded toward zero, in health points.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedMaxHealth(PlayerPedId()))
```

See also: SetHealthRechargeMultiplier, SetPedMaxHealth

---
name: WasPedKilledByStealth
kind: native
category: PED
status: stable
confidence: strong
---

# WasPedKilledByStealth

Checks whether the ped died in a stealth kill.

```lua
WasPedKilledByStealth(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped died in a stealth kill, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(WasPedKilledByStealth(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed

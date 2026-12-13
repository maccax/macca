---
name: WasPedKilledByStealth
kind: native
category: PED
status: experimental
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

Client only.

See also: DoesEntityExist, IsEntityAPed

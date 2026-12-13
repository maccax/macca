---
name: IsPedBeingStealthKilled
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedBeingStealthKilled

Checks whether the ped is the victim of a stealth kill.

```lua
IsPedBeingStealthKilled(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is the victim of a stealth kill, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed

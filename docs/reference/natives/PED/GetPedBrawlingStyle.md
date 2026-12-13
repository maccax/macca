---
name: GetPedBrawlingStyle
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedBrawlingStyle

Reads the ped’s brawling style identifier.

```lua
GetPedBrawlingStyle(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped’s brawling style identifier.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed

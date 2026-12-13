---
name: SetPedBrawlingStyle
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedBrawlingStyle

Selects the ped’s brawling style.

```lua
SetPedBrawlingStyle(ped: Ped, styleHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `styleHash` (Hash): Identifier of the requested style definition.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed

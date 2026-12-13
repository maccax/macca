---
name: IsPedUsingActionMode2
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedUsingActionMode2

Queries the ped’s alternate action-mode state.

```lua
IsPedUsingActionMode2(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the alternative action-mode check is active for this ped.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed

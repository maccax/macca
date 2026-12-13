---
name: SetEnableHandcuffs
kind: native
category: PED
status: experimental
confidence: probable
---

# SetEnableHandcuffs

Controls the ped’s handcuff state.

```lua
SetEnableHandcuffs(ped: Ped, enabled: boolean, cuffOption: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.
- `cuffOption` (boolean): Additional cuff switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed

---
name: SetPedUsingActionMode
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedUsingActionMode

Controls use of action movement mode by the ped.

```lua
SetPedUsingActionMode(ped: Ped, enabled: boolean, actionMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.
- `actionMode` (integer): Action-mode selector.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed

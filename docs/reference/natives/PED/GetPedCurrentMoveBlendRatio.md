---
name: GetPedCurrentMoveBlendRatio
kind: native
category: PED
status: experimental
confidence: guess
---

# GetPedCurrentMoveBlendRatio

Writes the current movement blend components.

```lua
GetPedCurrentMoveBlendRatio(ped: Ped, outBlendX: out<number>, outBlendY: out<number>): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `outBlendX` (out<number>): Writable output for the BlendX component.
- `outBlendY` (out<number>): Writable output for the BlendY component.

## Returns

true if the lookup succeeds. Read the separate output only for a successful lookup.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by GetPedCurrentMoveBlendRatio.
```

See also: DoesEntityExist, IsEntityAPed

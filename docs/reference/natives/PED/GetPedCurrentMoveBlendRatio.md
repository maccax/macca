---
name: GetPedCurrentMoveBlendRatio
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedCurrentMoveBlendRatio

Writes the current movement blend components.

```lua
GetPedCurrentMoveBlendRatio(ped: Ped): (boolean, number, number)
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

- `found` (boolean): True if the lookup succeeds. Read the separate output only for a successful lookup.
- `outBlendX` (number): X component of the movement blend.
- `outBlendY` (number): Y component of the movement blend.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, outBlendX, outBlendY = GetPedCurrentMoveBlendRatio(PlayerPedId())
print(found, outBlendX, outBlendY)
```

See also: DoesEntityExist, IsEntityAPed

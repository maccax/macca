---
name: SetEnableHandcuffs
kind: native
category: PED
status: stable
confidence: strong
---

# SetEnableHandcuffs

Enables or removes handcuffs. When the last option is true, only the physical restraint is requested.

```lua
SetEnableHandcuffs(ped: Ped, enabled: boolean, physicsOnly: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.
- `physicsOnly` (boolean): true: the physical constraint only; false: the whole state.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- ped: who gets them, or loses them
local function handcuffs(ped, on)
    SetEnableHandcuffs(ped, on, false)
end
```

See also: DoesEntityExist, IsEntityAPed

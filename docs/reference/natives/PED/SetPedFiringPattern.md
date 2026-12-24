---
name: SetPedFiringPattern
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedFiringPattern

Assigns a firing pattern to the ped.

```lua
SetPedFiringPattern(ped: Ped, patternHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `patternHash` (Hash): How it shoots, by its name or its hash: [values.md](../../values.md) has the 76 of them, for example "FIRING_PATTERN_FULL_AUTO_LONGARM" or "FIRING_PATTERN_SINGLE_SHOT".

## Returns

No return value.

## Notes

Client only. Tried in the game on 24/12/2026: in five seconds with a carbine, a man fires 7 rounds with FIRING_PATTERN_SINGLE_SHOT, 10 with FIRING_PATTERN_EXTRA_SLOW_SHOT, 15 without a pattern and 19 with FIRING_PATTERN_FULL_AUTO_LONGARM. An unknown name changes nothing.

## Example

```lua
-- a guard who fires one round at a time
local function careful(guard)
    SetPedFiringPattern(guard, 'FIRING_PATTERN_SINGLE_SHOT')
end
```

See also: DoesEntityExist, IsEntityAPed

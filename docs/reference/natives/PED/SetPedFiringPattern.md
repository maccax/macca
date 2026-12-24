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
- `patternHash` (Hash): Identifier of a firing-pattern definition. Observed values include 0xAB33510C.

## Returns

No return value.

## Notes

Client only. Tried in the game on 24/12/2026: in five seconds with a carbine, a man fires 7 rounds with FIRING_PATTERN_SINGLE_SHOT, 10 with FIRING_PATTERN_EXTRA_SLOW_SHOT, 15 without a pattern and 19 with FIRING_PATTERN_FULL_AUTO_LONGARM. An unknown name changes nothing.

## Example

```lua
SetPedFiringPattern(PlayerPedId(), patternHash)
```

See also: DoesEntityExist, IsEntityAPed

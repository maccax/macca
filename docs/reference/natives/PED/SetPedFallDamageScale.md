---
name: SetPedFallDamageScale
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedFallDamageScale

Sets the ped's fall-damage scale. Values outside the inclusive range -1 to 50 are ignored.

```lua
SetPedFallDamageScale(ped: Ped, damageScale: number): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `damageScale` (number): Unitless damage multiplier. Accepted range -1 to 50 inclusive. The meaning of -1 is not confirmed yet. Examples: -1, 15.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedFallDamageScale(PlayerPedId(), 1.0)
```

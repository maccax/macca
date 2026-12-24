---
name: SetPedShootRate
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedShootRate

Sets the ped's firing rate.

```lua
SetPedShootRate(ped: Ped, shootRate: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `shootRate` (integer): Positive rate setting. The game multiplies it by 0.01 and caps the converted value at 10. An input of 100 corresponds to a factor of 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 100 is the normal rate: this guard fires half as fast.
local function slow(guard)
    SetPedShootRate(guard, 50)
end
```

See also: DoesEntityExist, IsEntityAPed

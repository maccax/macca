---
name: SetPedShootRateForDuration
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedShootRateForDuration

Requests a temporary change in firing rate.

```lua
SetPedShootRateForDuration(ped: Ped, rate: integer, interval: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `rate` (integer): Strictly positive rate multiplied by 0.01.
- `interval` (integer): Delay added to the current counter. Unit unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 100 is the normal rate: this guard fires twice as fast for five seconds.
local function hurry(guard)
    SetPedShootRateForDuration(guard, 200, 5000)
end
```

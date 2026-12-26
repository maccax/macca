---
name: SetPedSecondaryWetnessAmount
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedSecondaryWetnessAmount

Sets a secondary wetness component. Its separate visual effect is not confirmed yet.

```lua
SetPedSecondaryWetnessAmount(ped: Ped, wetness: number): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `wetness` (number): Secondary value, zero and 0.2 observed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedSecondaryWetnessAmount(PlayerPedId(), 1.0)
```

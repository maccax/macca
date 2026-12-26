---
name: SetPedSecondaryWetnessAmount
kind: native
category: PED
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
SetPedSecondaryWetnessAmount(PlayerPedId(), 1.0)
```

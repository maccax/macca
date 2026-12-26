---
name: CreateModelSwap
kind: native
category: ENTITY
status: stable
confidence: strong
---

# CreateModelSwap

Substitutes one model for another within a region.

```lua
CreateModelSwap(position: vector3, radius: number, originalModel: int64, replacementModel: int64, swapOption: boolean = false): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `originalModel` (int64): Full ID of the original model.
- `replacementModel` (int64): Full ID of the replacement model.
- `swapOption` (boolean): Model-region option. Its effect across streaming or reload is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Macca brings the first model back when your resource stops.

## Example

```lua
CreateModelSwap(GetEntityCoords(PlayerPedId()), 1.0, 0, 0, true)
```

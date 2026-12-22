---
name: SetAssistedMovementRouteWeights
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetAssistedMovementRouteWeights

Sets two assisted route weights. Returns true if the route component was found.

```lua
SetAssistedMovementRouteWeights(amount: number, amountB: number): boolean
```

## Parameters

- `amount` (number): Value from 0 to 1.
- `amountB` (number): Second value clamped between zero and one.

## Returns

Sets two assisted route weights. Returns true if the route component was found.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetAssistedMovementRouteWeights(1.0, 1.0))
```

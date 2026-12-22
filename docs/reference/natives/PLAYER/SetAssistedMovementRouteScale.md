---
name: SetAssistedMovementRouteScale
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetAssistedMovementRouteScale

Sets a local player assisted route scale between zero and one.

```lua
SetAssistedMovementRouteScale(amount: number): void
```

## Parameters

- `amount` (number): Value from 0 to 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAssistedMovementRouteScale(1.0)
```

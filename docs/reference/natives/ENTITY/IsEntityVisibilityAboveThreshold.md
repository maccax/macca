---
name: IsEntityVisibilityAboveThreshold
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityVisibilityAboveThreshold

Checks whether the estimated visible share of the entity exceeds the threshold. Visibility tracking must have produced data.

```lua
IsEntityVisibilityAboveThreshold(entity: Entity, threshold: number): boolean
```

## Parameters

- `entity` (Entity): World entity reference.
- `threshold` (number): Visibility threshold in percent. The observed comparison is strict.

## Returns

Boolean result of the operation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityVisibilityAboveThreshold(PlayerPedId(), 1.0))
```

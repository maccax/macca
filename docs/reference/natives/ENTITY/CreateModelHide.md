---
name: CreateModelHide
kind: native
category: ENTITY
status: stable
confidence: strong
---

# CreateModelHide

Hides matching model instances in a region.

```lua
CreateModelHide(position: vector3, radius: number, modelId: Model, hideOption: boolean = false, extraHideOption: boolean = false): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `hideOption` (boolean): Model-region option. Its effect across streaming or reload is not confirmed yet.
- `extraHideOption` (boolean): Model-region option. Its effect across streaming or reload is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Macca shows the model again when your resource stops.

## Example

```lua
CreateModelHide(GetEntityCoords(PlayerPedId()), 1.0, 'akane', true, true)
```

---
name: CreateModelHideExcludingScriptObjects
kind: native
category: ENTITY
status: stable
confidence: strong
---

# CreateModelHideExcludingScriptObjects

Hides nearby instances of the model while keeping programmatically created objects visible.

```lua
CreateModelHideExcludingScriptObjects(position: vector3, radius: number, modelId: Model, hideOption: boolean = false): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `hideOption` (boolean): Model-region option. Its effect across streaming or reload is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Macca shows the model again when your resource stops.

## Example

```lua
CreateModelHideExcludingScriptObjects(GetEntityCoords(PlayerPedId()), 1.0, 'akane', true)
```

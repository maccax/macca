---
name: IsThisModelABoat
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsThisModelABoat

Checks whether the model is classified as a boat.

```lua
IsThisModelABoat(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

true if the model is classified as a boat, otherwise false.

## Notes

Client only. The model is resolved before the category is checked. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsThisModelABoat('akane'))
```

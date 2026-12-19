---
name: IsThisModelATrain
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsThisModelATrain

Checks whether the model is classified as a train.

```lua
IsThisModelATrain(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

true if the model is classified as a train, otherwise false.

## Notes

Client only. A non-vehicle model gives false. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsThisModelATrain(0))
```

---
name: IsThisModelABike
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsThisModelABike

Returns true for motorcycle and bicycle models. An unknown model or a different vehicle class gives false.

```lua
IsThisModelABike(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

Boolean. Returns true for motorcycle and bicycle models.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsThisModelABike(0))
```

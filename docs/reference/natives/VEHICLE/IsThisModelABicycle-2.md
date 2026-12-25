---
name: IsThisModelABicycle
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsThisModelABicycle

Checks whether the model is a bicycle.

```lua
IsThisModelABicycle(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

true if the model is a bicycle, otherwise false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsThisModelABicycle('akane'))
```

See also: IsThisModelACar, IsThisModelABoat

---
name: IsThisModelAPlane
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsThisModelAPlane

Checks whether the model is a plane.

```lua
IsThisModelAPlane(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

true if the model is a plane, otherwise false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsThisModelAPlane('akane'))
```

See also: IsThisModelACar, IsThisModelABoat

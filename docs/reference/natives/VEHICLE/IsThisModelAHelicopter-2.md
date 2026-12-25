---
name: IsThisModelAHelicopter
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsThisModelAHelicopter

Checks whether the model is a helicopter.

```lua
IsThisModelAHelicopter(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

true if the model is a helicopter, otherwise false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsThisModelAHelicopter('akane'))
```

See also: IsThisModelACar, IsThisModelABoat

---
name: IsThisModelACar
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsThisModelACar

Returns true for a vehicle model in the car class.

```lua
IsThisModelACar(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

Returns true for a vehicle model in the car class.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsThisModelACar('akane'))
```

See also: IsThisModelAQuadbike

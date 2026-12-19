---
name: IsThisModelAQuadbike
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsThisModelAQuadbike

Returns true for a vehicle model in the quadbike class.

```lua
IsThisModelAQuadbike(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

Returns true for a vehicle model in the quadbike class.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsThisModelAQuadbike(0))
```

See also: IsThisModelACar

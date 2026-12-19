---
name: GetClosestObjectOfType
kind: native
category: OBJECT
status: stable
confidence: verified
---

# GetClosestObjectOfType

Returns the nearest matching object, or 0 if none qualifies.

```lua
GetClosestObjectOfType(position: vector3, radius: number, modelId: Model, scriptCheck: boolean): Object
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `scriptCheck` (boolean): Requests a check on the calling context.

## Returns

The nearest matching object, or 0 if none qualifies.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetClosestObjectOfType(GetEntityCoords(PlayerPedId()), 1.0, 'akane', true))
```

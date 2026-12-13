---
name: GetClosestFirePos
kind: native
category: FIRE
status: experimental
confidence: probable
---

# GetClosestFirePos

Finds the position of the closest active fire to the supplied point.

```lua
GetClosestFirePos(outPosition: out<vector3>, position: vector3): boolean
```

## Parameters

- `outPosition` (out<vector3>): Writable, 16-byte aligned vector storage for the closest fire. Initialise it before the call and use the result only on success.
- `position` (vector3): World coordinates in metres, in x, y, z order.

## Returns

true when the nearest position was written. On failure the destination is left untouched.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- GetClosestFirePos requires typed storage for outPosition.
```

See also: StartScriptFire, StopFireInRange, GetNumberOfFiresInRange

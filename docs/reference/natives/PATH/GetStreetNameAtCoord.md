---
name: GetStreetNameAtCoord
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetStreetNameAtCoord

Writes name keys for the street and the crossing road near the given point.

```lua
GetStreetNameAtCoord(position: vector3, streetKey: out Hash, crossingKey: out Hash): void
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `streetKey` (out Hash): Writable 32-bit name key for the indicated road.
- `crossingKey` (out Hash): Writable 32-bit name key for the indicated road.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

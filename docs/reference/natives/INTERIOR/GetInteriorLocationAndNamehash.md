---
name: GetInteriorLocationAndNamehash
kind: native
category: INTERIOR
status: experimental
confidence: guess
---

# GetInteriorLocationAndNamehash

Writes the interior's location and name key.

```lua
GetInteriorLocationAndNamehash(interior: integer, positionOut: out vector3, nameKey: out Hash): void
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.
- `nameKey` (out Hash): Writable name key identifying the interior.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive

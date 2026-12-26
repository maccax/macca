---
name: AddCoverPointWithReference
kind: native
category: MAP
status: experimental
confidence: strong
---

# AddCoverPointWithReference

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a cover point with an optional reference and returns its ID.

```lua
AddCoverPointWithReference(coverId: integer, position: vector3, direction: number, usage: integer, height: integer, arc: integer, priority: boolean): integer
```

## Parameters

- `coverId` (integer): Reference cover point or minus one.
- `position` (vector3): World point to check.
- `direction` (number): Orientation passed without local conversion.
- `usage` (integer): Mode code to apply.
- `height` (integer): Height category from 0 to 2.
- `arc` (integer): Mode code to apply.
- `priority` (boolean): Option with an unknown effect.

## Returns

Creates a cover point with an optional reference and returns its ID.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddCoverPointWithReference(coverId, position, direction, usage, height, arc, priority)
```

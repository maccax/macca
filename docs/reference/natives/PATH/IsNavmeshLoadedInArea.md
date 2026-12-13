---
name: IsNavmeshLoadedInArea
kind: native
category: PATH
status: experimental
confidence: probable
---

# IsNavmeshLoadedInArea

Checks navigation mesh coverage between two world-space bounds.

```lua
IsNavmeshLoadedInArea(lowerCorner: vector3, upperCorner: vector3): boolean
```

## Parameters

- `lowerCorner` (vector3): Corner defining one extreme of the world-space query box.
- `upperCorner` (vector3): Corner defining one extreme of the world-space query box.

## Returns

Checks navigation mesh coverage between two world-space bounds.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

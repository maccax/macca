---
name: SetPlayerActionSpatialOverride
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SetPlayerActionSpatialOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets a spatial parameter for the action in the chosen scope. The exact component is not confirmed yet.

```lua
SetPlayerActionSpatialOverride(actionScope: bytes[48], spatialData: bytes[16]): void
```

## Parameters

- `actionScope` (bytes[48]): Full action scope with context and a nonzero key.
- `spatialData` (bytes[16]): Full spatial block, meaning of the fourth word not confirmed yet.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- actionScope: full action scope with context and a nonzero key
-- spatialData: full spatial block, meaning of the fourth word unconfirmed
SetPlayerActionSpatialOverride(actionScope, spatialData)
```

---
name: Unnamed_15446
kind: native
category: DRAW
status: experimental
confidence: strong
---

# Unnamed_15446

Fills a 12-byte result with two values and flags. The adapter returns true even when only the default data is available.

```lua
Unnamed_15446(selector: integer, result: output pointer): boolean
```

## Parameters

- `selector` (integer): Selects the record to inspect.
- `result` (output pointer): Storage receiving the result of this operation.

## Returns

Boolean. The adapter returns true even when only the default data is available.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

See also: GetScreenCoordFromWorldCoord

Nobody knows its real name yet: `Unnamed_15446` is a placeholder. An idea? Open an issue.

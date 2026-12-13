---
name: GetPathPositionAtDistance
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetPathPositionAtDistance

Interpolates a world position at the requested distance along the path. A second vector output is optional.

```lua
GetPathPositionAtDistance(pathId: uint32, distance: number, positionOut: output pointer, optionalVector: output pointer): boolean
```

## Parameters

- `pathId` (uint32): Identifier used to resolve the path.
- `distance` (number): Distance measured along the path. The conversion to metres is unconfirmed. Observed values (0, 1.0).
- `positionOut` (output pointer): Writable storage for the calculated position. The observed memory access extends at least 16 bytes from the base.
- `optionalVector` (output pointer): Optional storage for the second vector. A null reference skips this output.

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

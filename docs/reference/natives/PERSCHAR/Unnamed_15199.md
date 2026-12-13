---
name: Unnamed_15199
kind: native
category: PERSCHAR
status: experimental
confidence: guess
---

# Unnamed_15199

Publishes a 32-bit result through caller-owned storage and processes the two supplied codes.

```lua
Unnamed_15199(firstCode: uint32, secondCode: uint32, valueOut: output buffer (4 bytes minimum)): boolean
```

## Parameters

- `firstCode` (uint32): First code of the lookup or association.
- `secondCode` (uint32): Second code of the lookup or association. Observed literals include 492332190, 1753004417, 286719179, 659607730, 1035335258.
- `valueOut` (output buffer (4 bytes minimum)): Writable caller-owned value storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15199` is a placeholder. An idea? Open an issue.

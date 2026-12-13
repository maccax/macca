---
name: Unnamed_13838
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# Unnamed_13838

Resolves component 145 and writes the selected record to caller-owned storage for indices below 10.

```lua
Unnamed_13838(subject: bytes[16], slotIndex: uint32, recordOut: output buffer): boolean
```

## Parameters

- `subject` (bytes[16]): 16-byte subject reference resolved by the service.
- `slotIndex` (uint32): Index within the selected set of slots. Observed literals include 1, 4, 5, 7, 8.
- `recordOut` (output buffer): Writable caller-owned record storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_13838` is a placeholder. An idea? Open an issue.

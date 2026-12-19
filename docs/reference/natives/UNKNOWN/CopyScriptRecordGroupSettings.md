---
name: CopyScriptRecordGroupSettings
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# CopyScriptRecordGroupSettings

Copies selected fields from a source record into a destination record. Returns whether the source was found.

```lua
CopyScriptRecordGroupSettings(destinationId: integer, sourceId: integer): boolean
```

## Parameters

- `destinationId` (integer): Identifier of the existing destination group.
- `sourceId` (integer): Identifier of the source record to find.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CopyScriptRecordGroupSettings(0, 0))
```

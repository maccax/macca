---
name: ParsedDataReadChildIndices
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# ParsedDataReadChildIndices

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Copies a page of child indices and advances the cursor. Returns true if entries remain.

```lua
ParsedDataReadChildIndices(fileId: integer, nodeId: integer, destination: bytes[16], cursor: integer): (boolean, bytes[16], integer)
```

## Parameters

- `fileId` (integer): Identifier returned by ParsedDataLoadFileHash.
- `nodeId` (integer): Node identifier within the loaded file.
- `destination` (bytes[16]): Managed array descriptor receiving indices.
- `cursor` (integer): Starting offset advanced by the copied count.

## Returns

- `result` (boolean): Copies a page of child indices and advances the cursor. Returns true if entries remain.
- `destination` (bytes[16]): Managed array descriptor receiving indices.
- `cursor` (integer): Starting offset advanced by the copied count.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- fileId: identifier returned by ParsedDataLoadFileHash
-- nodeId: node identifier within the loaded file
-- destination: managed array descriptor receiving indices
-- cursor: starting offset advanced by the copied count
print(ParsedDataReadChildIndices(fileId, nodeId, destination, cursor))
```

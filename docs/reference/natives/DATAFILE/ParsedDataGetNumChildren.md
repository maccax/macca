---
name: ParsedDataGetNumChildren
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# ParsedDataGetNumChildren

Counts children of a node in a loaded data file. Returns zero if the file or node is unavailable.

```lua
ParsedDataGetNumChildren(fileId: integer, nodeId: integer): integer
```

## Parameters

- `fileId` (integer): File handle returned by ParsedDataLoadFileHash for this request.
- `nodeId` (integer): Node identifier belonging to this file.

## Returns

Child count, or zero for a missing file or node.

## Notes

Client only.

See also: ParsedDataUnloadFile, ParsedDataIsFileLoaded, ParsedDataLoadFileHash

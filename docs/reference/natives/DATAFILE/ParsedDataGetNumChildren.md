---
name: ParsedDataGetNumChildren
kind: native
category: DATAFILE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ParsedDataGetNumChildren(0, 0))
```

See also: ParsedDataUnloadFile, ParsedDataIsFileLoaded, ParsedDataLoadFileHash

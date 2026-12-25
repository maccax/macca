---
name: ParsedDataReleaseFileReference
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# ParsedDataReleaseFileReference

Requests release of a remaining reference to a parsed data file.

```lua
ParsedDataReleaseFileReference(fileId: integer): void
```

## Parameters

- `fileId` (integer): Identifier returned by ParsedDataLoadFileHash.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- fileId: identifier returned by ParsedDataLoadFileHash
ParsedDataReleaseFileReference(fileId)
```

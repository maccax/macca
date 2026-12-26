---
name: ParsedDataReleaseFileReference
kind: native
category: DATAFILE
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ParsedDataReleaseFileReference(0)
```

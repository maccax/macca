---
name: ParsedDataUnloadFile
kind: native
category: DATAFILE
status: stable
confidence: strong
---

# ParsedDataUnloadFile

Releases the caller's parsed-data file handle.

```lua
ParsedDataUnloadFile(fileId: integer): void
```

## Parameters

- `fileId` (integer): File handle returned by ParsedDataLoadFileHash for this request.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ParsedDataUnloadFile(0)
```

See also: ParsedDataIsFileLoaded, ParsedDataLoadFileHash, ParsedDataGetNumChildren

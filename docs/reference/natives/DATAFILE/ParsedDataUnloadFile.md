---
name: ParsedDataUnloadFile
kind: native
category: DATAFILE
status: experimental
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

Client only.

See also: ParsedDataIsFileLoaded, ParsedDataLoadFileHash, ParsedDataGetNumChildren

---
name: ParsedDataIsFileLoaded
kind: native
category: DATAFILE
status: experimental
confidence: verified
---

# ParsedDataIsFileLoaded

Tests whether a parsed-data file handle has finished loading and has data available.

```lua
ParsedDataIsFileLoaded(fileId: integer): boolean
```

## Parameters

- `fileId` (integer): File handle returned by ParsedDataLoadFileHash for this request.

## Returns

True when the request has usable data.

## Notes

Client only.

See also: ParsedDataUnloadFile, ParsedDataLoadFileHash, ParsedDataGetNumChildren

---
name: ParsedDataIsFileLoaded
kind: native
category: DATAFILE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ParsedDataIsFileLoaded(0))
```

See also: ParsedDataUnloadFile, ParsedDataLoadFileHash, ParsedDataGetNumChildren

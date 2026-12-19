---
name: ParsedDataLoadFileHash
kind: native
category: DATAFILE
status: stable
confidence: strong
---

# ParsedDataLoadFileHash

Requests a parsed-data file. Returns its handle or -1 if the request failed.

```lua
ParsedDataLoadFileHash(fileHash: Hash): integer
```

## Parameters

- `fileHash` (Hash): Registered name or hash of the parsed-data file to request.

## Returns

File handle, or -1 on failure.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ParsedDataLoadFileHash(fileHash))
```

See also: ParsedDataUnloadFile, ParsedDataIsFileLoaded, ParsedDataGetNumChildren

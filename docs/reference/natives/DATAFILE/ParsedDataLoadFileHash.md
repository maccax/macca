---
name: ParsedDataLoadFileHash
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# ParsedDataLoadFileHash

Requests a parsed-data file. Returns its handle or −1 if the request failed.

```lua
ParsedDataLoadFileHash(fileHash: Hash): integer
```

## Parameters

- `fileHash` (Hash): Registered name or hash of the parsed-data file to request.

## Returns

File handle, or −1 on failure.

## Notes

Client only.

See also: ParsedDataUnloadFile, ParsedDataIsFileLoaded, ParsedDataGetNumChildren

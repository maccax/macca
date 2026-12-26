---
name: ParsedDataIsFileHashValid
kind: native
category: PROPSET
status: stable
confidence: strong
---

# ParsedDataIsFileHashValid

Checks whether a file hash resolves to a usable identifier regardless of load state.

```lua
ParsedDataIsFileHashValid(fileHash: Hash): boolean
```

## Parameters

- `fileHash` (Hash): Data file hash.

## Returns

True if the file hash identifies a usable file ID regardless of loading state.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ParsedDataIsFileHashValid(fileHash))
```

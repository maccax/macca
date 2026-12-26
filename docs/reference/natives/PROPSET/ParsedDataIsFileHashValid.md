---
name: ParsedDataIsFileHashValid
kind: native
category: PROPSET
status: experimental
confidence: strong
---

# ParsedDataIsFileHashValid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a file hash resolves to a usable identifier regardless of load state.

```lua
ParsedDataIsFileHashValid(fileHash: Hash): boolean
```

## Parameters

- `fileHash` (Hash): Data file hash.

## Returns

Checks whether a file hash resolves to a usable identifier regardless of load state.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- fileHash: data file hash
print(ParsedDataIsFileHashValid(fileHash))
```

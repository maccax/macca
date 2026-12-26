---
name: ParsedDataLoadFileHashAsync
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# ParsedDataLoadFileHashAsync

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a data file load and returns a task reference.

```lua
ParsedDataLoadFileHashAsync(fileHash: Hash, context: int64, taskToken: integer): int64
```

## Parameters

- `fileHash` (Hash): Data file hash.
- `context` (int64): Managed request context.
- `taskToken` (integer): Task token supplied by the virtual machine.

## Returns

Requests a data file load and returns a task reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- fileHash: data file hash
-- context: managed request context
-- taskToken: task token supplied by the virtual machine
print(ParsedDataLoadFileHashAsync(fileHash, context, taskToken))
```

---
name: IsTextBlockLoading
kind: native
category: MAP
status: experimental
confidence: strong
---

# IsTextBlockLoading

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a request is pending for a text block that is not ready yet.

```lua
IsTextBlockLoading(blockHash: Hash): boolean
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

Checks whether a request is pending for a text block that is not ready yet.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- blockHash: hash of the localized text block
print(IsTextBlockLoading(blockHash))
```

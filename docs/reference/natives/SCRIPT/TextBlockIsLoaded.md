---
name: TextBlockIsLoaded
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TextBlockIsLoaded

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether all resources in the text block are loaded. A missing block returns false.

```lua
TextBlockIsLoaded(blockHash: Hash): boolean
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

Checks whether all resources in the text block are loaded. A missing block returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- blockHash: hash of the localized text block
print(TextBlockIsLoaded(blockHash))
```

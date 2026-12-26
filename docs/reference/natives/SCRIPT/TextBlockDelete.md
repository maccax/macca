---
name: TextBlockDelete
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# TextBlockDelete

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases the current context's request for a text block. A zero key is ignored.

```lua
TextBlockDelete(blockHash: Hash): void
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- blockHash: hash of the localized text block
TextBlockDelete(blockHash)
```

---
name: DoesTextBlockExist
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# DoesTextBlockExist

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a text block is registered and has resources, even before they load.

```lua
DoesTextBlockExist(blockHash: Hash): boolean
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

Checks whether a text block is registered and has resources, even before they load.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- blockHash: hash of the localized text block
print(DoesTextBlockExist(blockHash))
```

---
name: TextBlockRequest
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TextBlockRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a text block. True means the request passed validation. Check readiness separately.

```lua
TextBlockRequest(blockHash: Hash): boolean
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

Requests a text block. True means the request passed validation. Check readiness separately.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- blockHash: hash of the localized text block
print(TextBlockRequest(blockHash))
```

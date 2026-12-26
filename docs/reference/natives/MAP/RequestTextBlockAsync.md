---
name: RequestTextBlockAsync
kind: native
category: MAP
status: experimental
confidence: probable
---

# RequestTextBlockAsync

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a text block with a managed tracking object. The returned reference alone does not imply readiness.

```lua
RequestTextBlockAsync(blockHash: Hash, context: int64, typeCode: integer): int64
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.
- `context` (int64): Managed reference passed to the tracker.
- `typeCode` (integer): Managed result construction code, observed value 30570.

## Returns

Requests a text block with a managed tracking object. The returned reference alone does not imply readiness.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- blockHash: hash of the localized text block
-- context: managed reference passed to the tracker
-- typeCode: managed result construction code, observed value 30570
print(RequestTextBlockAsync(blockHash, context, typeCode))
```

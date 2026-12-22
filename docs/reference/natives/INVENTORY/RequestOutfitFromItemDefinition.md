---
name: RequestOutfitFromItemDefinition
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# RequestOutfitFromItemDefinition

Requests the outfit described by an item. Returns a task token even on the failure path.

```lua
RequestOutfitFromItemDefinition(outfitItem: Hash, requestContext: int64, taskToken: integer): int64
```

## Parameters

- `outfitItem` (Hash): Hash of an item definition linked to an outfit.
- `requestContext` (int64): Managed request context. Use zero for no context.
- `taskToken` (integer): Token supplied by the task manager.

## Returns

Requests the outfit described by an item. Returns a task token even on the failure path.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RequestOutfitFromItemDefinition(outfitItem, requestContext, taskToken)
```

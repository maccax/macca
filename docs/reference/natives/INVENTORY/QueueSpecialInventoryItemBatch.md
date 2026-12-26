---
name: QueueSpecialInventoryItemBatch
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# QueueSpecialInventoryItemBatch

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues a list of item operations and returns the task token. The direction of any item movement is not confirmed yet.

```lua
QueueSpecialInventoryItemBatch(specialInventory: integer, pendingList: int64, batchFirst: boolean, batchSecond: boolean, requestContext: int64, taskToken: integer): int64
```

## Parameters

- `specialInventory` (integer): Valid special ID mapped to an inventory. Exclude -1.
- `pendingList` (int64): Managed reference to a list of item operations.
- `batchFirst` (boolean): First batch option. Effect unknown.
- `batchSecond` (boolean): Second batch option. Effect unknown.
- `requestContext` (int64): Managed request context. Use zero for no context.
- `taskToken` (integer): Token supplied by the task manager.

## Returns

Queues a list of item operations and returns the task token. The direction of any item movement is not confirmed yet.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
QueueSpecialInventoryItemBatch(specialInventory, pendingList, batchFirst, batchSecond, requestContext, taskToken)
```

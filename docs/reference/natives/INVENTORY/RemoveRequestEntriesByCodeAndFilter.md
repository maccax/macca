---
name: RemoveRequestEntriesByCodeAndFilter
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# RemoveRequestEntriesByCodeAndFilter

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Can remove request entries by code and filter, then compact the list. The result is separate from the remaining count.

```lua
RemoveRequestEntriesByCodeAndFilter(requestId: integer, code: integer, filter: integer): boolean
```

## Parameters

- `requestId` (integer): Active request token.
- `code` (integer): Code of the entries to process.
- `filter` (integer): Additional criterion, zero disables this filter.

## Returns

Boolean. An invalid low halfword in the first identifier gives false.

## Notes

Experimental client call.

See also: ReleaseOutfit, RequestOutfitForPedFromKit

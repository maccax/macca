---
name: RemoveRequestEntriesByCode
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# RemoveRequestEntriesByCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Can remove matching entries from the request and compact its list. Returns the processing result.

```lua
RemoveRequestEntriesByCode(requestId: integer, code: integer): boolean
```

## Parameters

- `requestId` (integer): Valid request token.
- `code` (integer): Code to match without a secondary filter.

## Returns

Boolean. Checks two identifiers and returns false when the first low halfword is the invalid sentinel.

## Notes

Experimental client call.

See also: ReleaseOutfit, RequestOutfitForPedFromKit

---
name: GetEventGroupEntryCodes
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# GetEventGroupEntryCodes

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the codes associated with an event group entry as a managed collection.

```lua
GetEventGroupEntryCodes(packedKey: int64): int64
```

## Parameters

- `packedKey` (int64): Full pair returned by GetEventGroupEntryKeyPair.

## Returns

Returns the codes associated with an event group entry as a managed collection.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- packedKey: full pair returned by GetEventGroupEntryKeyPair
print(GetEventGroupEntryCodes(packedKey))
```

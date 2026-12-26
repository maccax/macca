---
name: IsTextBlockLoading
kind: native
category: MAP
status: stable
confidence: strong
---

# IsTextBlockLoading

Checks whether a request is pending for a text block that is not ready yet.

```lua
IsTextBlockLoading(blockHash: Hash): boolean
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

True if the text block has a pending request and is still unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsTextBlockLoading(blockHash))
```

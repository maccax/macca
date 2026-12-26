---
name: TextBlockRequest
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# TextBlockRequest

Requests a text block. True means the request passed validation. Check readiness separately.

```lua
TextBlockRequest(blockHash: Hash): boolean
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

True if the text block request passed validation, even if loading is incomplete.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(TextBlockRequest(blockHash))
```

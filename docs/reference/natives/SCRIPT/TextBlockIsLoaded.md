---
name: TextBlockIsLoaded
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# TextBlockIsLoaded

Checks whether all resources in the text block are loaded. A missing block returns false.

```lua
TextBlockIsLoaded(blockHash: Hash): boolean
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

True if the block exists and all its resources are loaded.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(TextBlockIsLoaded(blockHash))
```

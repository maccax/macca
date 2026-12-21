---
name: BgGetScriptIdFromNameHash
kind: native
category: AUDIO
status: stable
confidence: verified
---

# BgGetScriptIdFromNameHash

Finds a background script by name hash and returns its index or -1.

```lua
BgGetScriptIdFromNameHash(scriptName: Hash): integer
```

## Parameters

- `scriptName` (Hash): Script name hash.

## Returns

Finds a background script by name hash and returns its index or -1.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(BgGetScriptIdFromNameHash(scriptName))
```

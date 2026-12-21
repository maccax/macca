---
name: IsBackgroundScript
kind: native
category: AUDIO
status: stable
confidence: verified
---

# IsBackgroundScript

Checks whether a thread belongs to a background script.

```lua
IsBackgroundScript(threadId: integer): boolean
```

## Parameters

- `threadId` (integer): Thread ID, distinct from the script index.

## Returns

Checks whether a thread belongs to a background script.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsBackgroundScript(0))
```

---
name: AttachPlayerActionTextWithFlags
kind: native
category: PLAYER
status: stable
confidence: verified
---

# AttachPlayerActionTextWithFlags

Copies text from a managed text object into an action entry when the selector is nonzero. The entry also retains the supplied flags.

```lua
AttachPlayerActionTextWithFlags(actionId: uint32, textObject: int64, selector: integer, flags: integer): void
```

## Parameters

- `actionId` (uint32): Identifier of the action being processed. Unsigned integer input. Its valid application range is unresolved.
- `textObject` (int64): Managed reference to localized text.
- `selector` (integer): Nonzero key to attach to the text.
- `flags` (integer): Options stored alongside the text.

## Returns

No return value.

## Notes

Client only. Wait for a verified binding before invoking it. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- actionId and textObject come from the game; the third value cannot be 0.
AttachPlayerActionTextWithFlags(actionId, textObject, 1, 0)
```

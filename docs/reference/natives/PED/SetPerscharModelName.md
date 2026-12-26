---
name: SetPerscharModelName
kind: native
category: PED
status: experimental
confidence: verified
---

# SetPerscharModelName

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Overrides the persistent character's model and applies it to linked records.

```lua
SetPerscharModelName(characterHash: Hash, pedModel: Model): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.
- `pedModel` (Model): Registered 64-bit character model identifier.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPerscharModelName(characterHash, pedModel)
```

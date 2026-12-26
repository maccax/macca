---
name: GetCombatBehaviourData
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# GetCombatBehaviourData

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Copies combat behaviour data into the supplied buffer. Returns false and leaves the buffer untouched for an unknown key.

```lua
GetCombatBehaviourData(behaviourKey: Hash): (boolean, bytes[128])
```

## Parameters

- `behaviourKey` (Hash): Key of an existing combat behaviour.

## Returns

- `result` (boolean): Copies combat behaviour data into the supplied buffer. Returns false and leaves the buffer untouched for an unknown key.
- `behaviourOut` (bytes[128]): 16-byte aligned 128-byte output buffer that may hold managed references.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetCombatBehaviourData(behaviourKey)
```

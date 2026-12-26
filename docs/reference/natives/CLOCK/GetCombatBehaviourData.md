---
name: GetCombatBehaviourData
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetCombatBehaviourData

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, behaviourOut = GetCombatBehaviourData(behaviourKey)
print(result, behaviourOut)
```

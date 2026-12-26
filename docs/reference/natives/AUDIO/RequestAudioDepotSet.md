---
name: RequestAudioDepotSet
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# RequestAudioDepotSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests an audio set and returns its index. An existing set can be reused.

```lua
RequestAudioDepotSet(depotIndex: uint32, setHash: Hash, option: boolean): integer
```

## Parameters

- `depotIndex` (uint32): Depot selector, 2 observed.
- `setHash` (Hash): Hash of the requested set.
- `option` (boolean): Stored request option, effect unknown.

## Returns

Requests an audio set and returns its index. An existing set can be reused.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- depotIndex: depot selector, 2 observed
-- setHash: hash of the requested set
print(RequestAudioDepotSet(depotIndex, setHash, true))
```

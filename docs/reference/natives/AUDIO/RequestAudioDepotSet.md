---
name: RequestAudioDepotSet
kind: native
category: AUDIO
status: stable
confidence: strong
---

# RequestAudioDepotSet

Requests an audio set and returns its index. An existing set can be reused.

```lua
RequestAudioDepotSet(depotIndex: uint32, setHash: Hash, option: boolean): integer
```

## Parameters

- `depotIndex` (uint32): Depot selector, 2 observed.
- `setHash` (Hash): Hash of the requested set.
- `option` (boolean): Stored request option, effect unknown.

## Returns

The index of the requested audio set, possibly an existing one.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RequestAudioDepotSet(0, setHash, true))
```

---
name: CreatePedTaskFromPopulationSet
kind: native
category: PED
status: experimental
confidence: strong
---

# CreatePedTaskFromPopulationSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Prepares ped creation by choosing an entry in a population set. Returns a task reference.

```lua
CreatePedTaskFromPopulationSet(populationSet: Hash, position: vector3, spawnDirection: number, spawnChoiceA: boolean, spawnChoiceB: boolean, spawnChoiceC: boolean, spawnKeyList: int64, spawnChoiceD: boolean, spawnPair: int64, taskRequest: int64, taskToken: integer): int64
```

## Parameters

- `populationSet` (Hash): Hash of a valid nonempty population set.
- `position` (vector3): World position.
- `spawnDirection` (number): Heading passed to ped creation. Unit not confirmed yet.
- `spawnChoiceA` (boolean): First creation option. Preserve the original request setting.
- `spawnChoiceB` (boolean): Second creation option. Exact effect unknown.
- `spawnChoiceC` (boolean): Third creation option, passed independently of the first two.
- `spawnKeyList` (int64): Optional managed list of four-byte keys. The builder collects up to sixteen nonzero keys.
- `spawnChoiceD` (boolean): Fourth creation option passed to the task builder.
- `spawnPair` (int64): Two four-byte words packed into one slot. Exact use unknown.
- `taskRequest` (int64): Managed task request reference. Keep the engine-issued value.
- `taskToken` (integer): Token supplied by the task manager.

## Returns

Prepares ped creation by choosing an entry in a population set. Returns a task reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CreatePedTaskFromPopulationSet(populationSet, position, spawnDirection, spawnChoiceA, spawnChoiceB, spawnChoiceC, spawnKeyList, spawnChoiceD, spawnPair, taskRequest, taskToken)
```

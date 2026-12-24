---
name: SetWeatherType
kind: native
category: MISC
status: stable
confidence: verified
---

# SetWeatherType

Changes the weather to the selected weather type.

```lua
SetWeatherType(weatherType: Hash, optionA: boolean = true, optionB: boolean = true, transition: boolean, duration: number, optionE: boolean = false, optionF: boolean = false): void
```

## Parameters

- `weatherType` (Hash): The weather, by its name or its hash: [weather.md](../../weather.md) has the 60 of them, for example "AM_Clear" or "AM_Thunder_Storm". Even an unknown one can reset the pending settings.
- `optionA` (boolean, true by default): With optionB true and no transition: sets the weather at once. Alone: looks for this weather in the game's schedule, with no effect if it is not there. Both false: nothing changes.
- `optionB` (boolean, true by default): See optionA. Alone: keeps the requested weather in memory without changing the one you see.
- `transition` (boolean): true, with a duration: moves gradually to this weather; optionA, optionB and optionE no longer count.
- `duration` (number): How long the transition takes, in seconds. 0: no transition, even when transition is true. Never negative.
- `optionE` (boolean): Counts only without a transition, with optionA and optionB true. What it looks like is unknown.
- `optionF` (boolean): true resets two values related to rain. What they look like is unknown.

## Returns

No return value.

## Notes

Client only. An immediate change uses true, true, false, 0.0, false, true after the weather name. The individual flag effects and transition time unit remain unconfirmed.

## Example

```lua
SetWeatherType("am_clear", true, true, false, 0.0, false, true)
```

See also: GetPrevWeatherTypeHashName

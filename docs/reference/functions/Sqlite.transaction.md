---
name: Sqlite.transaction
kind: function
category: DATA
status: stable
confidence: verified
---

# Sqlite.transaction

Writes several things in the SQLite file of your resource, data/sqlite/<resource>.db: nothing to install, and no other resource reads it, all of them or none: the money and the car of a purchase.

```lua
Sqlite.transaction(steps: table): (boolean, integer?)
```

## Parameters

- `steps` (table): 1 to 1000 writes, in order: { sql, values, changes = 1 }, or by name: { sql = 'UPDATE ...', values = { ... }, changes = 1 }. changes (optional) is the number of rows the step must write; any other number undoes everything.

## Returns

true when everything is kept. false and the number of the step whose changes was not met: nothing is kept. In JavaScript: true or false alone, and [false, step] with a second argument, { detail: true }.

## Notes

Server only, in a thread or an event handler: the script waits, the server does not. An error of the database is an error of your script: pcall catches it. The file is made at the first call. Whole numbers over 2^53 come as text; a BOOLEAN column gives true or false; dates come as text. While your resource stops, it returns nil at once and the write is still done, before anything the restarted resource asks.

## Example

```lua
-- Enough money, or nothing happens at all. To call from a thread.
local function buy(playerId, model, price)
    return Sqlite.transaction({
        { 'UPDATE players SET money = money - ? WHERE id = ? AND money >= ?', { price, playerId, price }, changes = 1 },
        { 'INSERT INTO cars (owner, model) VALUES (?, ?)', { playerId, model } },
    })
end
CreateThread(function()
    if not buy(12, 'akane', 5000) then print('not enough money') end
end)
```

See also: Sqlite.execute

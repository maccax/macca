---
name: Database.transaction
kind: function
category: DATA
status: stable
confidence: verified
---

# Database.transaction

Writes several things in the database of the server (MariaDB, MySQL or PostgreSQL), shared by every resource, all of them or none: the money and the car of a purchase.

```lua
Database.transaction(steps: table): (boolean, integer?)
```

## Parameters

- `steps` (table): 1 to 1000 writes, in order: { sql, values, changes = 1 }, or by name: { sql = 'UPDATE ...', values = { ... }, changes = 1 }. changes (optional) is the number of rows the step must write; any other number undoes everything.

## Returns

true when everything is kept. false and the number of the step whose changes was not met: nothing is kept. In JavaScript: true or false alone, and [false, step] with a second argument, { detail: true }.

## Notes

Server only, in a thread or an event handler: the script waits, the server does not. An error of the database is an error of your script: pcall catches it. The address of the database is database_url, in data/secrets.cfg; without it, the call is an error. Whole numbers over 2^53 come as text; a BOOLEAN column gives true or false; dates come as text. While your resource stops, it returns nil at once and the write is still done, before anything the restarted resource asks. CREATE, ALTER, DROP and TRUNCATE are refused in it: the database could not undo them.

## Example

```lua
-- Enough money, or nothing happens at all. To call from a thread.
local function buy(playerId, model, price)
    return Database.transaction({
        { 'UPDATE players SET money = money - ? WHERE id = ? AND money >= ?', { price, playerId, price }, changes = 1 },
        { 'INSERT INTO cars (owner, model) VALUES (?, ?)', { playerId, model } },
    })
end
CreateThread(function()
    if not buy(12, 'akane', 5000) then print('not enough money') end
end)
```

See also: Database.execute

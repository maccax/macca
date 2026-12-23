-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : settings of the queue (on the server only: no player receives them)

Config = {}

-- Who goes first: the first right the player has gives their priority, the highest first. With none: 0, the order of arrival.
-- In permissions.cfg, for a group: add_ace group.admin queue.staff allow
-- or for one player:               add_ace identifier.macca:<their identifier> queue.friend allow
Config.Priorities = {
    { right = 'queue.staff', priority = 100 },
    { right = 'queue.friend', priority = 10 },
}

-- After a lost connection, their slot, or their place in line, waits for them this long (in seconds).
Config.KeepSeconds = 60

-- The texts, by language (locales/*.lua fill them); English for the others.
Locales = {}

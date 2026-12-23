name 'macca-example-queue'
author 'Macca'
version '1.0.0'
description "Example: the queue of a full server, in order of arrival, with priorities and a slot kept after a lost connection"

server_scripts {
    'bootstrap/sv_main.lua',
    'locales/*.lua',
    'modules/**/sv_*.lua',
}

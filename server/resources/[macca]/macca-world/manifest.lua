name 'macca-world'
author 'Macca'
version '1.0.0'
description "The shared world: the same time, weather and police for every player; the density of the population (population_*Density)"

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}

server_scripts {
    'bootstrap/sv_main.lua',
    'modules/**/sv_*.lua',
}

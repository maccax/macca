name 'macca-example-loop'
author 'Macca'
version '1.0.0'
description 'Example: loops that run every frame (counting the frames, holding a native "this frame")'

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/**/cl_*.lua',
}

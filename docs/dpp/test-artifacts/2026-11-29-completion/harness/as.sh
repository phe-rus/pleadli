#!/bin/bash
# as.sh <name>: lock the screen and sign in as another person through the real sign-in screen (PIN 000000)
cd "$(dirname "$0")"
bun wd.ts js "location.href=location.origin+'/'; return 1" >/dev/null; bun wd.ts wait 3
bun wd.ts click 'button[aria-label="Sign out"]' 2>/dev/null || bun wd.ts clicktext "Sign out"
bun wd.ts wait 2
bun wd.ts clicktext "$1"
bun wd.ts wait 1
bun wd.ts js "return document.body.innerText.slice(0,300)"

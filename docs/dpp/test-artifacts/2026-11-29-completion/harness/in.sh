#!/bin/bash
# in.sh "Name": sign in through the real sign-in screen (PIN 000000), whoever is signed in
cd "$(dirname "$0")"
bash as.sh "$1" >/dev/null
bun wd.ts type 'input[type=password]' 000000 >/dev/null
bun wd.ts key 'input[type=password]' $'' >/dev/null
bun wd.ts wait 2
bun wd.ts js "return document.body.innerText.slice(0,200)"

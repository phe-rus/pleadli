# Assist keys: office key, own key, office server (spec, 2026-12-03)

Status: **built 2026-12-03 with the proposed defaults** (own keys off by default; own key first; administrator sees holder names; stored in the office database; office server not shown as a third source yet). Seen in the DPP window: administrator switch, officer's "My own key" card, key saved and shown as "...4321", holder named for the administrator; the key is not in any read or the log. Live Gemini run (test install switched to Gemini, fictional questions only): an officer with no own key was answered through the office key (model gemini-3.5-flash-lite); after the same officer saved an own key the call was answered through it and the log names the officer; with own keys switched off the stored key was ignored (requests use the office key) and saving a new one was refused ("The office has not allowed officers to use their own key."). Tests: 5 in `domain/assist.rs` pass; "acknowledgement still required" relies on the existing check

## 1. Today

One mode exists: `institution_key`. An administrator picks a provider and model and pastes one key; it is stored in the office database (`assist_settings.api_key`, inside the encrypted database) and every officer with the Assist capability uses it. The administrator acknowledges once (`acknowledged_by`) that case text goes to the provider. Names are hidden by default (`hide_names`). A development key in `.env.local` is read in debug builds only. An OpenAI-compatible server on the local network (Ollama) already works with `base_url` and no key, but the screen does not present it as a choice.

Weaknesses: one officer using the free allowance can exhaust it for everyone; an officer who already has their own key cannot use it; the office key is the only way in, so a small office with no budget has no Assist at all.

## 2. Three sources, one rule

| Source | Whose key | Where it is stored | Who can use it |
|--------|-----------|--------------------|----------------|
| **Office key** (exists) | The office | Office database | Every officer with the Assist capability |
| **My own key** (new) | The officer | That officer's own record only, never shown to others or exported | That officer only |
| **Office server** (exists, unlabelled; the "maybe") | None | Address only | Everyone on the same network; case text never leaves the building |

The Assist panel always says which one it is using ("Using the office key", "Using your own key", "Using the office server") so nobody is surprised about where text goes or whose allowance is spent.

## 3. Rules that do not change with the source

- The administrator's acknowledgement is still required before anything is sent, whatever the source. An own key does not bypass it.
- Hide-names stays on unless the administrator turns it off; it applies to all three.
- Every call is logged with the officer and the source, never the key and never the text.
- The administrator can switch own keys off ("Officers may use their own key": off by default). Where it is off, only the office key and office server exist.
- Precedence when more than one is available: own key (if allowed and present), then office server, then office key. The officer can pick another from the panel.
- Keys are never in an exported file, a backup the office shares, or a log line. Only the last four characters are shown.

## 4. What building it needs

1. `assist_settings.allow_own_keys` (bool, default 0).
2. Table `assist_officer_keys(officer_id, provider, api_key, created_at)`, sealed with the same database key; one row per officer per provider; deleted when the officer is removed or when they press "Remove my key".
3. `GET/PUT/DELETE /api/assist/my-key` for the signed-in officer only (no admin read of the value).
4. In `domain/assist.rs`, resolve the source per call from the actor; return the source name with the reply so the panel can show it.
5. Assist settings: a switch for own keys and a plain "Office server" card (address, test button). Assist panel: a line naming the source, and "Use my own key" in the officer's settings.
6. Tests: own key never returned by any read; officer A cannot use officer B's key; own key refused when the switch is off; acknowledgement still required.

## 5. Decisions for the owner

1. Own keys: allowed by default, or off until the administrator allows them? (Proposed: off.)
2. Precedence: own key first, as proposed, or office key first so the office budget is used before personal keys?
3. Should the administrator see which officers have an own key set (not the key)? (Proposed: yes, a count and names, because the office is answerable for where case text goes.)
4. Own key storage: office database only (proposed, simplest) or sealed again under the officer's PIN so it is unreadable even to an administrator with database access? The second is stronger and costs a re-entry after a PIN reset.
5. The office server: show it as a third source now, or keep it hidden until a real office wants it? (The owner called it a maybe.)

## 6. Test plan once built (fictional data only)

Gemini through the dev key as the office key, then as an own key, then with own keys switched off; Ollama as the office server only if a small local model is wanted again (parked by the owner on 2026-12-03).

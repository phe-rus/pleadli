-- Remand proceedings: the dates Article 23(6) of the Constitution actually
-- counts from (Constitution (Bail Guidelines for Courts of Judicature)
-- (Practice) Directions, 2022, paras 9 and 10).
--
-- Before this, the mandatory-bail date was the prison admission date plus 60
-- or 180 days. That is wrong in three ways: the constitutional period runs
-- from remand in custody "in respect of that offence" (arrest, prison
-- admission, transfer and a later remand warrant are different dates), it
-- stops on trial commencement (60 days) or committal (180 days), and one
-- person can have several proceedings at once.
--
-- One row is one offence/proceeding. Dates are instants (midnight EAT of the
-- court's date). `first_remand_on` is NULL until someone has established it
-- from the court record; the application then says "remand date requires
-- verification" and never substitutes the admission date.
--
-- Forward-only. Existing remand prisoners get one proceeding each. Their
-- first remand date is taken ONLY from the earliest remand warrant issue date
-- already on file, marked unverified, so an officer must confirm it.

CREATE TABLE remand_proceedings (
    id TEXT PRIMARY KEY,
    prisoner_id TEXT NOT NULL REFERENCES prisoners(id),
    episode_id TEXT,
    offence TEXT,
    high_court_only INTEGER NOT NULL DEFAULT 0,
    arrested_on INTEGER,
    -- First judicial remand in custody for THIS offence.
    first_remand_on INTEGER,
    -- court_record | warrant | earliest_warrant_on_file | transfer_dossier
    first_remand_basis TEXT,
    first_remand_verified INTEGER NOT NULL DEFAULT 0,
    -- Custody for this offence was broken and resumed. The legal counting rule
    -- for that is not settled in the product, so it is flagged for verification.
    custody_interrupted INTEGER NOT NULL DEFAULT 0,
    -- 60-day rule (23(6)(b)): the day trial began.
    trial_commenced_on INTEGER,
    -- 180-day rule (23(6)(c)): the day the case was committed to the High Court.
    committed_on INTEGER,
    -- A court order granting bail (the entitlement is then answered by the court).
    bail_ordered_on INTEGER,
    closed_on INTEGER,
    closed_reason TEXT,
    note TEXT,
    created_at INTEGER NOT NULL DEFAULT (cast(unixepoch('subsecond') * 1000 as integer)),
    updated_at INTEGER NOT NULL DEFAULT (cast(unixepoch('subsecond') * 1000 as integer))
);
CREATE INDEX idx_remand_proceedings_prisoner ON remand_proceedings (prisoner_id);

INSERT INTO remand_proceedings
    (id, prisoner_id, episode_id, offence, high_court_only, first_remand_on, first_remand_basis, first_remand_verified, note)
SELECT lower(hex(randomblob(16))), p.id, p.episode_id, p.offence, p.high_court_only_offence,
       (SELECT MIN(i.issued_on) FROM instruments i
         WHERE i.prisoner_id = p.id AND i.kind = 'remand_warrant' AND i.issued_on IS NOT NULL AND i.status != 'superseded'),
       CASE WHEN EXISTS (SELECT 1 FROM instruments i WHERE i.prisoner_id = p.id AND i.kind = 'remand_warrant' AND i.issued_on IS NOT NULL AND i.status != 'superseded')
            THEN 'earliest_warrant_on_file' END,
       0,
       'Created from an earlier record. Confirm the first remand date from the court record.'
FROM prisoners p
WHERE p.status = 'unconvicted' AND p.current_status = 'in_custody';

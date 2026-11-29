-- Plea bargaining, the court's own outcomes, and what an appeal or a revision is about.
--
-- A plea negotiation is its own record on the file: the Judicature (Plea Bargain)
-- Rules, 2016, let either side begin one before sentence (r.5), require the court
-- to be told while it goes on (r.8(2)), the agreement to be explained to the
-- accused by an advocate or a justice of the peace (r.10), and let the court
-- reject it (r.13) or either party withdraw before sentence (r.14). A proposed
-- agreement is not a plea and not the end of the prosecution: only the court's
-- acceptance and sentence conclude it, and that is the court's act.
CREATE TABLE plea_negotiations (
    id TEXT PRIMARY KEY,
    prosecution_file_id TEXT NOT NULL REFERENCES prosecution_files(id),
    -- Who opened the discussion (r.5): the prosecution, the accused or the accused's advocate.
    initiated_by TEXT NOT NULL CHECK (initiated_by IN ('prosecution', 'accused', 'advocate')),
    started_at INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'negotiating'
        CHECK (status IN ('negotiating', 'terms_proposed', 'agreed', 'with_court', 'accepted', 'rejected', 'withdrawn')),
    -- The terms (r.6): what is dropped or reduced, the plea, the sentence the prosecution will recommend, cooperation.
    terms_charges TEXT,
    terms_sentence TEXT,
    terms_cooperation TEXT,
    -- Facts the parties agree, and what weighs on the sentence (Schedule 1 of the Rules).
    agreed_facts TEXT,
    aggravating TEXT,
    mitigating TEXT,
    advocate_name TEXT,
    -- Who explained the agreement to the accused before signing (r.10): advocate or justice_of_peace.
    explained_by TEXT CHECK (explained_by IS NULL OR explained_by IN ('advocate', 'justice_of_peace')),
    explained_at INTEGER,
    -- Disclosure of the investigation material to the accused (r.7).
    disclosed_at INTEGER,
    -- The victim's views were sought (the Rules aim to involve the victim; the final decision stays with the prosecutor).
    victim_consulted_at INTEGER,
    victim_views TEXT,
    agreed_at INTEGER,
    -- The court told of the negotiation and its view on sentence sought (r.8(2)).
    court_informed_at INTEGER,
    judicial_officer TEXT,
    -- The court's decision on the agreement (r.13), or who withdrew and when (r.14).
    court_decided_at INTEGER,
    court_reasons TEXT,
    withdrawn_by TEXT CHECK (withdrawn_by IS NULL OR withdrawn_by IN ('prosecution', 'accused')),
    withdrawn_at INTEGER,
    created_by TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX plea_negotiations_file ON plea_negotiations (prosecution_file_id);

-- What the court itself decided on a prosecution: acts of the court, never of the office.
-- An appeal or a revision is about one of these (or an order).
CREATE TABLE court_outcomes (
    id TEXT PRIMARY KEY,
    prosecution_file_id TEXT NOT NULL REFERENCES prosecution_files(id),
    kind TEXT NOT NULL CHECK (kind IN ('conviction', 'acquittal', 'sentence', 'dismissed', 'discharged', 'order')),
    decided_on INTEGER NOT NULL,
    court TEXT NOT NULL,
    case_number TEXT,
    -- The sentence, or the substance of the order.
    detail TEXT,
    recorded_by TEXT,
    created_at INTEGER NOT NULL
);
CREATE INDEX court_outcomes_file ON court_outcomes (prosecution_file_id);

-- What an appeal or a revision file is about. The file is its own file (own number, own
-- cover), linked to the trial; this says which decision of which court it is against.
CREATE TABLE appeal_details (
    prosecution_file_id TEXT PRIMARY KEY REFERENCES prosecution_files(id),
    -- Who brings it: the State (the office), the accused, or another party.
    appellant TEXT NOT NULL CHECK (appellant IN ('state', 'accused', 'other')),
    -- What it is against.
    against TEXT NOT NULL CHECK (against IN ('conviction', 'acquittal', 'sentence', 'order', 'other')),
    outcome_id TEXT REFERENCES court_outcomes(id),
    decision_date INTEGER,
    court_below TEXT,
    case_below TEXT,
    appeal_court TEXT,
    appeal_case_number TEXT,
    notice_filed_at INTEGER,
    grounds TEXT,
    -- How the appeal or the revision ended, when it has.
    result TEXT CHECK (result IS NULL OR result IN ('allowed', 'dismissed', 'varied', 'withdrawn', 'abandoned')),
    result_at INTEGER,
    result_note TEXT,
    updated_at INTEGER NOT NULL
);

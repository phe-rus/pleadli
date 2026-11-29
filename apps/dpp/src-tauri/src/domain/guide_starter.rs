//! The legal guide's starter offences for Uganda: what each one needs proved,
//! the papers it usually rests on, and what is often missing.
//!
//! Source of the law: the Penal Code Act, Cap. 120 (the numbering Ugandan
//! charge sheets use today), read from the Act's own text on WIPO Lex on
//! 2026-11-25. "Proving" lines are the Act's elements in plain words, each with
//! the section they come from. "Papers" and "gaps" are practice, written from
//! those elements: they are a starting draft for the office to correct, never
//! the law. The ULII 2024 revised edition renumbers these sections; this file
//! follows Cap. 120 until the office says otherwise. Research notes:
//! docs/dpp/research/penal-code-elements-2026-11-25.md

pub struct Starter {
    pub key: &'static str,
    pub title: &'static str,
    pub refs: &'static str,
    pub wording: &'static str,
    pub particulars: &'static str,
    pub proving: &'static [&'static str],
    pub papers: &'static [&'static str],
    pub gaps: &'static [&'static str],
    pub words: &'static [&'static str],
}

const WHO: &str = "The accused is the person who did it";

pub const STARTER_UG: &[Starter] = &[
    Starter {
        key: "theft",
        title: "Theft",
        refs: "254, 261",
        wording: "Theft contrary to sections 254 and 261 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], stole [the thing], the property of [owner].",
        proving: &[
            "The accused took the thing, or converted it to the use of someone other than its owner (s. 254(1))",
            "It was something capable of being stolen (s. 253)",
            "It belonged to someone else: the general or special owner (s. 254(1))",
            "It was taken without a claim of right (s. 254(1))",
            "It was taken fraudulently: to keep it for good, or one of the other intents in s. 254(2)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the person it was taken from",
            "Statement of anyone who saw the taking or the accused with the thing",
            "Statement of the officer who arrested or recovered it",
            "Exhibit list, with the thing and where it is kept",
            "Proof it belonged to the complainant: receipt, description, a mark",
            "Statement of the accused",
        ],
        gaps: &[
            "No statement from the person who recovered the item",
            "Nothing showing the item belonged to the complainant",
            "Value of the item not stated",
            "Nothing linking the accused to the item if he was not caught with it",
        ],
        words: &[
            "Special owner: anyone with a charge or lien on the thing, or a right that comes from holding it (s. 254)",
            "Penalty: imprisonment not exceeding ten years, unless another punishment is set for the kind of thing taken (s. 261)",
        ],
    },
    Starter {
        key: "grievous_harm",
        title: "Grievous harm",
        refs: "219",
        wording: "Doing grievous harm contrary to section 219 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], unlawfully did grievous harm to [complainant].",
        proving: &[
            "The accused did harm to the complainant (harm: any bodily hurt, disease or disorder, permanent or temporary, s. 2)",
            "The harm is grievous: a maim, dangerous harm, serious or permanent injury to health or likely to be, permanent disfigurement, or permanent or serious injury to an organ, membrane or sense (s. 2)",
            "It was done unlawfully (s. 219)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Medical report on the injury, signed by the medical officer, saying what the harm is and how serious",
            "Statement of the complainant",
            "Statement of anyone who saw it",
            "Statement of the officer who arrested the accused",
            "Exhibit list: the weapon, clothing, photographs of the injury",
            "Statement of the accused",
        ],
        gaps: &[
            "Medical report missing, or it does not say the harm is serious or permanent",
            "No weapon or no account of it",
            "Complainant not yet examined, or examined too late to show the injury",
            "No independent witness to who did it",
        ],
        words: &[
            "Maim: the destruction or permanent disabling of any external or internal organ, membrane or sense (s. 2)",
            "Dangerous harm: harm endangering life (s. 2)",
            "Penalty: a felony, imprisonment for seven years (s. 219)",
        ],
    },
    Starter {
        key: "actual_bodily_harm",
        title: "Assault occasioning actual bodily harm",
        refs: "236",
        wording: "Assault occasioning actual bodily harm contrary to section 236 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], assaulted [complainant], thereby occasioning actual bodily harm.",
        proving: &[
            "The accused assaulted the complainant",
            "The assault caused actual bodily harm (harm: any bodily hurt, disease or disorder, permanent or temporary, s. 2)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Medical report on the injury",
            "Statement of the complainant",
            "Statement of anyone who saw it",
            "Statement of the officer who arrested the accused",
            "Statement of the accused",
        ],
        gaps: &[
            "Medical report missing",
            "Nothing showing the injury came from this assault",
            "No independent witness",
        ],
        words: &[
            "Penalty: a misdemeanour, imprisonment for five years (s. 236)",
            "Common assault, with no harm, is s. 235: a misdemeanour, one year",
        ],
    },
    Starter {
        key: "breaking_in",
        title: "Housebreaking",
        refs: "295",
        wording: "Housebreaking contrary to section 295(1) of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], broke and entered the dwelling house of [owner] with intent to commit a felony, namely [felony].",
        proving: &[
            "The accused broke and entered the building, or entered it and broke out (s. 295(1))",
            "The building was used as a human dwelling (s. 295(1))",
            "He meant to commit a felony in it, or did commit one (s. 295(1))",
            "If charged as burglary: it was at night, between half-past six in the evening and half-past six in the morning (s. 295(2), s. 2)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the occupant",
            "Scene examination: how the building was broken, photographs",
            "Statement of anyone who saw the accused there",
            "Exhibit list: stolen things recovered, tools used",
            "Statement of the officer who arrested the accused",
            "Statement of the accused",
        ],
        gaps: &[
            "No evidence of the breaking (damage, forced entry)",
            "Time of the offence not fixed, so night cannot be shown",
            "Felony meant not stated",
            "Nothing putting the accused at the house",
        ],
        words: &[
            "Dwelling house includes any building or structure, or part of one, kept by the owner or occupier as a residence (s. 2)",
            "Penalty: a felony, seven years; at night it is burglary, ten years (s. 295)",
            "Entering a dwelling without breaking, to commit a felony, is s. 296",
        ],
    },
    Starter {
        key: "breaking_building",
        title: "Breaking into a building and committing a felony",
        refs: "297",
        wording: "Breaking into a building and committing a felony contrary to section 297 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], broke and entered the [shop, warehouse, store, office, school or place of worship] of [owner] and committed a felony in it, namely [felony].",
        proving: &[
            "The accused broke and entered the building, or committed a felony in it and broke out (s. 297)",
            "The building is a schoolhouse, shop, warehouse, store, office, counting house, place of worship, or a building next to a dwelling house and occupied with it (s. 297)",
            "He committed a felony in it (s. 297)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the owner or keeper",
            "Scene examination: how the building was broken, photographs",
            "Statement of anyone who saw the accused there",
            "Exhibit list: what was taken, tools used",
            "Statement of the officer who arrested the accused",
            "Statement of the accused",
        ],
        gaps: &[
            "No evidence of the breaking",
            "The felony committed inside is not proved (what was stolen, who owned it)",
            "Kind of building not stated",
        ],
        words: &[
            "Penalty: a felony, imprisonment for seven years (s. 297)",
            "Breaking and entering with intent to commit a felony, without proof one was done, is s. 298: five years",
        ],
    },
    Starter {
        key: "criminal_trespass",
        title: "Criminal trespass",
        refs: "302",
        wording: "Criminal trespass contrary to section 302 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], entered upon property in the possession of [owner] with intent to [commit an offence / intimidate, insult or annoy] [person].",
        proving: &[
            "The accused entered upon property, or having entered lawfully stayed on it (s. 302(a), (b))",
            "The property was in the possession of another person (s. 302(a))",
            "He meant to commit an offence, or to intimidate, insult or annoy someone (s. 302)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the person in possession of the property",
            "Statement of anyone who saw the accused there",
            "Statement of the officer who arrested the accused",
            "Statement of the accused",
        ],
        gaps: &[
            "Who had possession of the property is not shown",
            "Nothing shows what the accused meant by entering",
        ],
        words: &["Penalty: a misdemeanour, imprisonment for one year (s. 302)"],
    },
    Starter {
        key: "conspiracy",
        title: "Conspiracy",
        refs: "390",
        wording: "Conspiracy to commit a felony contrary to section 390 of the Penal Code Act.",
        particulars: "[Accused] and [others], on or about [date] at [place], conspired together to commit a felony, namely [felony].",
        proving: &[
            "The accused agreed with at least one other person (s. 390: conspires with another)",
            "The agreement was to commit a felony, or an act abroad that would be a felony in Uganda and an offence where it was to be done (s. 390)",
            "The felony agreed on is named",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statements of the other people said to be in the agreement",
            "Messages, calls or records showing the arrangement",
            "Statement of the officer who arrested the accused",
            "Statement of the accused",
        ],
        gaps: &[
            "Only one person is charged and no other is identified",
            "Nothing shows an agreement, only that each acted",
            "The felony agreed on is not named",
        ],
        words: &[
            "Penalty: a felony, seven years, or the lesser maximum of the felony itself if that is under seven years (s. 390)",
            "Conspiracy to commit a misdemeanour is s. 391: five years",
        ],
    },
    Starter {
        key: "murder",
        title: "Murder",
        refs: "188, 189",
        wording: "Murder contrary to sections 188 and 189 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], with malice aforethought caused the death of [deceased].",
        proving: &[
            "A person died (s. 188)",
            "The accused's act or omission caused the death (s. 188: causes the death of another person by an unlawful act or omission)",
            "The act or omission was unlawful (s. 188)",
            "It was done with malice aforethought: an intention to cause the death of any person, or knowledge that the act or omission will probably cause the death of some person, even if accompanied by indifference or a wish that death not follow (s. 191)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Post-mortem report: identity of the deceased and cause of death",
            "Statements of anyone who saw the act or the accused with the deceased",
            "Statement of the person who identified the body",
            "Statement of the officer who arrested the accused and of the scene officer",
            "Exhibit list: weapon, clothing, photographs of the scene",
            "Statement of the accused, with the charge-and-caution record",
        ],
        gaps: &[
            "No post-mortem report, or it does not give the cause of death",
            "Nothing showing intention or knowledge: only that a death followed",
            "No identification of the body",
            "Provocation (s. 192) or another defence raised in the accused's statement and not answered",
        ],
        words: &[
            "Malice aforethought is not a separate state of mind to prove: it is shown by evidence of either circumstance in s. 191",
            "Killing in the heat of passion on sudden provocation is manslaughter only (s. 192, 193)",
            "Penalty as printed in the text read: death (s. 189). The office should confirm the sentencing position it applies today",
        ],
    },
    Starter {
        key: "manslaughter",
        title: "Manslaughter",
        refs: "187, 190",
        wording: "Manslaughter contrary to sections 187 and 190 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], by an unlawful act or omission caused the death of [deceased].",
        proving: &[
            "A person died (s. 187(1))",
            "The accused's unlawful act or omission caused the death (s. 187(1))",
            "If the case is an omission: it amounted to culpable negligence to discharge a duty tending to the preservation of life or health (s. 187(2))",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Post-mortem report",
            "Statements of witnesses to the act or to the duty owed",
            "Statement of the officer who arrested the accused",
            "Statement of the accused",
        ],
        gaps: &[
            "No post-mortem report, or no cause of death",
            "An omission case with nothing showing the duty or the negligence",
            "The cause of death is not tied to the accused's act",
        ],
        words: &[
            "Murder reduced on provocation is manslaughter (s. 192)",
            "Penalty as printed: imprisonment for life (s. 190)",
        ],
    },
    Starter {
        key: "robbery",
        title: "Robbery",
        refs: "285, 286(1)",
        wording: "Robbery contrary to sections 285 and 286(1) of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], stole [the thing], the property of [owner], and immediately before or after the stealing used or threatened to use actual violence to [person] in order to obtain or keep the thing or to overcome resistance.",
        proving: &[
            "The accused stole the thing (s. 285; the elements of theft, s. 254)",
            "At, immediately before or immediately after the stealing, the accused used or threatened to use actual violence to a person or property (s. 285)",
            "The violence was used to obtain or keep the thing, or to prevent or overcome resistance to its being stolen or kept (s. 285)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the person robbed",
            "Statements of anyone who saw it",
            "Medical form for any injury",
            "Exhibit list: the thing taken, anything used, clothing",
            "Identification record: parade or recognition, and the conditions at the scene",
            "Statement of the arresting officer and of the accused",
        ],
        gaps: &[
            "Identification by one witness at night with no description or parade",
            "Nothing showing the violence came with the taking",
            "Nothing showing the thing belonged to the complainant",
        ],
        words: &[
            "Penalty on conviction by a magistrate's court: ten years; by the High Court: life (s. 286(1))",
            "Where a deadly weapon is used or threatened, or death or grievous harm is caused, the High Court sentences to death (s. 286(2)): see Aggravated robbery",
        ],
    },
    Starter {
        key: "aggravated_robbery",
        title: "Aggravated robbery",
        refs: "285, 286(2)",
        wording: "Aggravated robbery contrary to sections 285 and 286(2) of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], stole [the thing], the property of [owner], and at or immediately before or after the stealing used or threatened to use a deadly weapon, namely [weapon], [or caused grievous harm / death to [person]].",
        proving: &[
            "Every element of robbery (s. 285): theft, with actual violence or a threat of it to obtain or keep the thing or overcome resistance",
            "At, immediately before or immediately after the robbery the offender used or threatened to use a deadly weapon, or caused death or grievous harm to any person (s. 286(2))",
            "The weapon was a deadly weapon: any instrument made or adapted for shooting, stabbing or cutting, or one that is likely to cause death when used for offensive purposes (s. 286(3))",
            "Anyone else charged was jointly concerned in the robbery (s. 286(2))",
            WHO,
        ],
        papers: &[
            "Charge sheet naming the weapon or the harm",
            "Statement of the person robbed",
            "Statements of other witnesses",
            "The weapon as an exhibit, or evidence of what it was",
            "Medical form or post-mortem report if harm or death is alleged",
            "Identification record",
            "Statement of the arresting officer and of the accused",
        ],
        gaps: &[
            "The weapon was not recovered and no witness describes it",
            "Grievous harm alleged with no medical form",
            "Identification by one witness at night",
        ],
        words: &[
            "In this edition aggravated robbery is not a section of its own: it is robbery (s. 285) with s. 286(2)",
            "Penalty as printed: death, on conviction by the High Court (s. 286(2)). The office should confirm the sentencing position it applies today",
        ],
    },
    Starter {
        key: "false_pretences",
        title: "Obtaining by false pretences",
        refs: "304, 305",
        wording: "Obtaining goods by false pretences contrary to section 305 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], by the false pretence that [what was said or done], and with intent to defraud, obtained from [person] [the thing].",
        proving: &[
            "The accused made a representation by words, writing or conduct, of a matter of fact, past or present (s. 304)",
            "The representation was false in fact (s. 304)",
            "The accused knew it was false or did not believe it to be true (s. 304)",
            "By it the accused obtained from another person, or induced delivery of, something capable of being stolen (s. 305)",
            "The accused intended to defraud (s. 305)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the person deceived: what was said, what they believed, what they handed over",
            "Documents or messages carrying the representation",
            "Proof it was false: records, the true position",
            "Proof of what was handed over and its value: receipts, bank records",
            "Statement of the accused",
        ],
        gaps: &[
            "Only a promise about the future: the section needs a statement of present or past fact",
            "Nothing showing the accused knew it was false",
            "Nothing showing the thing was handed over because of the representation",
        ],
        words: &[
            "Penalty as printed: a felony, imprisonment for five years (s. 305)",
            "Obtaining the execution of a security by false pretences is s. 306",
        ],
    },
    Starter {
        key: "receiving_stolen",
        title: "Receiving stolen property",
        refs: "314",
        wording: "Receiving stolen property contrary to section 314(1) of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], received or retained [the property], knowing or having reason to believe it to have been feloniously stolen, taken, extorted, obtained or disposed of.",
        proving: &[
            "The property had been feloniously stolen, taken, extorted, obtained or disposed of (s. 314(1))",
            "The accused received or retained it (s. 314(1))",
            "The accused knew, or had reason to believe, that it had been so dealt with (s. 314(1))",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Proof of the original theft or taking: the owner's statement, the earlier charge",
            "Proof the property is the same: marks, serial numbers, the owner's identification",
            "Statement of the officer who found it with the accused",
            "Evidence of what the accused knew: the price paid, the place, what was said",
            "Statement of the accused",
        ],
        gaps: &[
            "No proof the property was stolen: the thief is not identified and the owner has not identified it",
            "Nothing showing knowledge or reason to believe",
            "Possession is shown but not that it was received",
        ],
        words: &[
            "Penalty as printed: a felony, imprisonment for fourteen years (s. 314(1))",
            "Where the property was taken in a way that is only a misdemeanour, receiving it is a misdemeanour with the same punishment as the taking (s. 314(2))",
        ],
    },
    Starter {
        key: "malicious_damage",
        title: "Malicious damage to property",
        refs: "335(1)",
        wording: "Malicious injury to property contrary to section 335(1) of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], wilfully and unlawfully destroyed or damaged [property], the property of [owner].",
        proving: &[
            "The accused destroyed or damaged property (s. 335(1))",
            "It was done wilfully (s. 335(1))",
            "It was done unlawfully (s. 335(1))",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the owner: what the property was and what was done to it",
            "Statements of anyone who saw it",
            "Photographs and a scene note",
            "Valuation or repair estimate",
            "Statement of the arresting officer and of the accused",
        ],
        gaps: &[
            "No photographs or description of the damage",
            "Nothing showing the damage was deliberate",
            "No value of the loss",
        ],
        words: &[
            "Penalty as printed: imprisonment for five years if no other punishment is provided (s. 335(1))",
            "Section 335 goes on to harsher cases, for example damage by explosion to a dwelling house or vessel: read the whole section before charging",
        ],
    },
    Starter {
        key: "arson",
        title: "Arson",
        refs: "327",
        wording: "Arson contrary to section 327 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], wilfully and unlawfully set fire to [building / vessel / stack / mine], the property of [owner].",
        proving: &[
            "The accused set fire to something (s. 327)",
            "It was a building or structure, a vessel, a stack of cultivated vegetable produce or fuel, or a mine or its workings (s. 327(a) to (d))",
            "It was done wilfully (s. 327)",
            "It was done unlawfully (s. 327)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the owner or occupier",
            "Fire brigade or scene report: where it started and how",
            "Photographs of the scene",
            "Statements of anyone who saw the accused there or set the fire",
            "Valuation of the loss",
            "Statement of the arresting officer and of the accused",
        ],
        gaps: &[
            "Nothing showing the fire was set, as opposed to accidental",
            "Nothing placing the accused at the scene",
            "The thing burned is not one of the kinds in s. 327",
        ],
        words: &[
            "Penalty as printed: a felony, imprisonment for life (s. 327)",
            "Attempting to set fire, or setting fire to something so placed that a s. 327 thing is likely to catch, is s. 328",
        ],
    },
    Starter {
        key: "forgery",
        title: "Forgery",
        refs: "342, 345, 347",
        wording: "Forgery contrary to sections 342 and 347 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], with intent to defraud or deceive, made a false document, namely [document].",
        proving: &[
            "The accused made a false document (s. 342)",
            "It was false in one of the ways in s. 345: it purports to be what it is not, it was altered without authority so as to change its effect, matter was introduced without authority while it was being drawn up, or it was signed in another person's name or a fictitious name without authority",
            "It is a document within the Code's meaning (s. 343: not a trademark or other sign of commerce)",
            "The accused intended to defraud or to deceive (s. 342)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "The false document, original not copy",
            "The genuine document or specimen it is compared with",
            "Handwriting or document examiner's report if authorship is disputed",
            "Statement of the person whose name or authority was used",
            "Statement of the person who was shown or relied on the document",
            "Statement of the accused",
        ],
        gaps: &[
            "Only a copy of the document, not the original",
            "No examiner's report where the accused denies writing it",
            "Making is shown but not the intent to defraud or deceive",
        ],
        words: &[
            "Penalty as printed: a felony, imprisonment for three years unless the circumstances or the kind of document carry another punishment (s. 347)",
            "Wills, titles to land, judicial records, powers of attorney, notes and bills have their own higher punishments (s. 348); uttering a false document is s. 351",
        ],
    },
    Starter {
        key: "common_assault",
        title: "Common assault",
        refs: "235",
        wording: "Common assault contrary to section 235 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], unlawfully assaulted [complainant].",
        proving: &[
            "The accused assaulted the complainant (s. 235)",
            "It was unlawful (s. 235)",
            "It was not done in circumstances for which the Code gives a greater punishment (s. 235)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the complainant",
            "Statements of anyone who saw it",
            "Medical form, if there was any injury",
            "Statement of the arresting officer and of the accused",
        ],
        gaps: &[
            "Injury is alleged but there is no medical form: consider whether it is s. 236 (actual bodily harm) or only s. 235",
            "Self-defence or provocation raised by the accused and not answered",
        ],
        words: &[
            "Penalty as printed: a misdemeanour, imprisonment for one year (s. 235)",
            "An assault occasioning actual bodily harm is s. 236: five years",
            "The Act in this edition gives no definition of assault in the places read; the office should add its working definition",
        ],
    },
    Starter {
        key: "rape",
        title: "Rape",
        refs: "123, 124",
        wording: "Rape contrary to sections 123 and 124 of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], had unlawful carnal knowledge of [complainant], a woman or girl, without her consent [or: with her consent obtained by force, threats, intimidation, fear of bodily harm or false representations as to the nature of the act].",
        proving: &[
            "The accused had unlawful carnal knowledge of the complainant (s. 123)",
            "The complainant is a woman or girl (s. 123)",
            "It was without her consent, or her consent was obtained by force, by threats or intimidation of any kind, by fear of bodily harm, or by false representations as to the nature of the act, or, for a married woman, by the accused personating her husband (s. 123)",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Statement of the complainant, taken with care for her",
            "Medical examination report on the complainant, with the date and time it was done",
            "Statements of anyone she told first, and of anyone who saw her soon after",
            "Statement of the officer who arrested the accused and of the scene officer",
            "Exhibit list: clothing, samples, anything from the scene, with how they were kept",
            "Identification record if the accused was not known to her",
            "Statement of the accused, with the charge-and-caution record",
        ],
        gaps: &[
            "No medical examination, or it was done late or does not record findings",
            "Consent is the issue and nothing records the force, threat, fear or deception relied on",
            "Identification by the complainant alone with no description or parade where the accused was a stranger",
            "Exhibits taken but no record of who held them or where they were kept",
        ],
        words: &[
            "Cap. 120 numbering. The revised edition (Chapter 128, 2024) numbers the same offence 110, 111 and 112",
            "\"Carnal knowledge\" is not defined in the text read; the office should add its working definition",
            "Attempted rape is s. 125: life imprisonment, with or without corporal punishment as printed in Cap. 120",
            "Penalty as printed in the text read: death (s. 124). The office should confirm the sentencing position it applies today",
        ],
    },
    Starter {
        key: "defilement",
        title: "Defilement",
        refs: "129(1)",
        wording: "Defilement contrary to section 129(1) of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], performed a sexual act with [complainant], a person below the age of eighteen years.",
        proving: &[
            "The accused performed a sexual act with the complainant (s. 129(1))",
            "A sexual act is penetration of the vagina, mouth or anus, however slight, of any person by a sexual organ, or the unlawful use of any object or organ by a person on a sexual organ of another person (s. 129(7))",
            "The complainant was below the age of eighteen years when it happened (s. 129(1))",
            WHO,
        ],
        papers: &[
            "Charge sheet",
            "Proof of the complainant's age: birth certificate, baptism or school record, or a medical age assessment",
            "Medical examination report on the complainant, with the date and time",
            "Statement of the complainant, taken with care for a child",
            "Statements of the parent or guardian and of anyone she or he told",
            "Medical examination of the accused as to HIV status, which the section requires when a person is charged (s. 129(6))",
            "Statement of the officer who arrested the accused",
            "Statement of the accused, with the charge-and-caution record",
        ],
        gaps: &[
            "Age is not proved by a document or an assessment: only the complainant's or a parent's word",
            "No medical report, or it does not record findings that fit the date",
            "No HIV medical examination of the accused on file",
            "The accused is a child: check the child-to-child sex provisions that follow s. 129 before charging",
            "A circumstance that makes it aggravated (see Aggravated defilement) is on the papers but the charge is plain defilement",
        ],
        words: &[
            "Consent is not an element of this offence as written in s. 129(1): the section turns on the sexual act and the age",
            "Penalty as printed: a felony, life imprisonment (s. 129(1)). An attempt is an offence carrying up to eighteen years (s. 129(2))",
            "Where the offender is a child under twelve, the matter goes under Part VI of the Children Act; where two children each twelve or over are involved, each is dealt with under Part XII of the Children Act (the child-to-child sex section after s. 129)",
            "On conviction the court may order compensation to the victim (the compensation section after s. 129)",
            "Cap. 120 numbering, as amended by the Penal Code (Amendment) Act 2007 (Act 8 of 2007). The Cap. 120 text on WIPO Lex still has the old s. 129 (a girl under eighteen, death), so the subsection numbers here are those of the revised edition's s. 116, which restates the amended section; the numbers of the two sections that follow it are not confirmed. A prosecutor should check against the amended Cap. 120 before relying on them",
        ],
    },
    Starter {
        key: "aggravated_defilement",
        title: "Aggravated defilement",
        refs: "129(3), 129(4)",
        wording: "Aggravated defilement contrary to section 129(3) of the Penal Code Act.",
        particulars: "[Accused], on [date] at [place], performed a sexual act with [complainant], a person below the age of eighteen years, [the circumstance: below fourteen / the accused being HIV positive / a parent, guardian or person in authority over her or him / a person with a disability / a serial offender].",
        proving: &[
            "Every element of defilement: a sexual act with a person below the age of eighteen (s. 129(1), (7))",
            "At least one of the circumstances in s. 129(4): the complainant is below fourteen; the accused is infected with HIV; the accused is a parent or guardian of, or a person in authority over, the complainant; the complainant has a disability; or the accused is a serial offender",
            "For a serial offender: a previous conviction for defilement or aggravated defilement (s. 129(7))",
            "For a disability: a substantial functional limitation of daily life activities caused by a physical, mental or sensory impairment and environmental barriers (s. 129(7))",
            WHO,
        ],
        papers: &[
            "Charge sheet naming the circumstance relied on",
            "Proof of the complainant's age: birth certificate, school record or medical age assessment",
            "Medical report on the complainant",
            "Medical examination of the accused as to HIV status (s. 129(6)), and its result if HIV is the circumstance",
            "Proof of the relationship or authority: statement of the parent or guardian, school or community record",
            "Proof of disability: medical or disability assessment",
            "Certificate or record of the previous conviction, if serial offender",
            "Statement of the complainant, taken with care for a child, and of the arresting officer and accused",
        ],
        gaps: &[
            "The circumstance is alleged but nothing proves it: no HIV result, no record of the authority, no assessment of the disability, no record of the earlier conviction",
            "Age under fourteen is not proved by a document or an assessment",
            "The charge names no circumstance",
        ],
        words: &[
            "The circumstances are in s. 129(4); the definitions of disability, serial offender and sexual act are in s. 129(7)",
            "Penalty as printed: death on conviction by the High Court (s. 129(3)). The office should confirm the sentencing position it applies today. An attempt in these circumstances carries life imprisonment (s. 129(5))",
            "The revised edition marks this subsection as corrected by General Notice 2917 of 2024",
            "Cap. 120 numbering, as amended by Act 8 of 2007; subsection numbers taken from the revised edition's s. 116 (Chapter 128, 2024). A prosecutor should check them against the amended Cap. 120",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_starter_is_complete_and_has_its_own_key() {
        let mut keys = std::collections::HashSet::new();
        for s in STARTER_UG {
            assert!(keys.insert(s.key), "{} is repeated", s.key);
            assert!(
                s.proving.len() >= 3
                    && !s.papers.is_empty()
                    && !s.gaps.is_empty()
                    && !s.words.is_empty(),
                "{} is thin",
                s.key
            );
            assert!(
                s.proving.iter().all(|p| !p.contains('\u{2014}')),
                "{} has an em-dash",
                s.key
            );
            assert!(
                s.wording.contains("Penal Code Act") && s.particulars.starts_with("[Accused]"),
                "{} wording",
                s.key
            );
        }
    }
}

# Pleadli office guide

Police, DPP and Prisons, candidate 0.1.6, prepared 29 November 2026.

**Delivery status:** the guide is ready for review, but the 0.1.6 Windows installers have not yet been produced or accepted. It must accompany verified installer downloads before it is issued as the final client handover. Published downloads currently remain at 0.1.5.

## Choose your application

| Application | Work it supports |
| --- | --- |
| Pleadli Police | Complaints, station diary, investigations, statements, exhibits, custody, referrals and station supervision |
| Pleadli DPP | Registry, allocation, perusal, prosecution decisions, further inquiries, court work, complaints and legal advisory |
| Pleadli Prisons | Reception, judicial instruments, prisoner records, sentences, Gate, security, health, welfare and rehabilitation |

Each application keeps the institution’s records on its office computer. Several authorised officers can use that computer with individual accounts. **Several computers sharing one office’s records is not available in this release.** Local network or phone access is a separate capability, not shared desktop records.

## Install and start

1. Use [Pleadli Downloads](https://pleadli.com/downloads). The page offers a versioned Windows x64 MSI only when a published release and its download information agree. Check that the version offered is the version your office has approved. The candidate does not have a working 0.1.6 download yet.
2. Ask your office IT administrator to review the installer’s publisher and integrity information. Pleadli uses its own publisher certificate. This can produce a Windows trust warning on an unmanaged computer; consult IT before proceeding.
3. Install the application for your institution. Open it and read the licence agreement.
4. Select your country and language. Enter the actual station, prosecution office or prison particulars, then choose the sign in protection your institution requires.
5. Create the administrator and the people who will use the application. Give each person their own secret. Do not use demonstration credentials for institutional work.
6. Check the office name, officer roles and paper particulars before recording live work or issuing documents.

The release target is Windows x64. Linux and macOS installer delivery is not claimed in this package. Desktop languages are English, French and Swahili. The French and Swahili translations have not yet had a native speaker review.

## Accounts and responsibilities

The administrator manages people, sign in rules, licensing and recovery. This does not itself appoint a station commander, make a person a prosecutor or authorise clinical work.

In Police, record who commands the station separately from the administrator account. The station commander, the officer who restricts an investigation and officers on its access list can open a restricted case. Use individual accounts when handing investigations to another officer.

In DPP, register and allocate files according to the office’s role permissions. A prosecutor reviews the evidence and records the decision. Assist cannot confer that authority.

In Prisons, reception and records, Gate, custody, health, welfare and rehabilitation have distinct responsibilities. Use the appropriate account. A medical note is not automatically available to every officer.

Sign out before another officer starts work. Keep sign in secrets private. Disable a departed officer’s account through the existing people controls rather than reusing it for someone else.

## A normal Police matter

Record a complaint or station diary entry first. An ordinary report need not become a criminal case. When an investigation is warranted, open the case, link the people involved and give responsibility to an investigating officer.

Record meaningful statements and exhibits, and keep received papers with the case. Record medical material, arrest, custody or charges only when the facts require them. Custody time starts from the arrest; arrival, admission and temporary absence do not restart it. Record the actual lawful outcome, including police bond when appropriate.

Refer the file to the appropriate DPP office. Keep subsequent instructions, additional investigation material and resubmissions consistent with the original reference.

## A normal DPP matter

Register the physical or electronic material received and allocate it to a prosecutor. Peruse the file, assess its evidence and record gaps. If further inquiry is needed, issue specific instructions and retain the subsequent material on the existing file.

Record the reasoned prosecution decision. A matter with insufficient evidence can be declined. Review the complete draft paperwork before issue. Record court dates and what actually happened; a scheduled date is not proof that a hearing took place. Use the separate Complaints and Legal advisory registers for work that does not require a criminal file.

## A normal Prisons matter

Receive and verify the judicial instrument. A Police file or DPP decision alone is not authority for prison admission. Record identity, prisoner number, the first judicial remand date, property, classification and accommodation against the proper authority.

Keep sentences and remand proceedings distinct. If a court has not stated how sentences run together, preserve the uncertainty for review. A warning, missing administrative paper or computed date is not a substitute for a lawful decision.

Record departure to court and return at the Gate. Keep counts, security events, health, welfare and rehabilitation under the appropriate officers. A transfer carries its dossier and must be received at the other facility. For discharge, record what lawfully ended every active detention authority, then record the actual physical discharge. An authority recorded in error is corrected through its event history, not deleted without attribution.

## Send and receive

Police and DPP have signed, encrypted package exchange. Ask the receiving office for the **receiving address shown by its Postbox**, rather than assuming its institution address is its mailbox. An address with no receiving computer is refused.

Connection setup currently requires the administrator’s involvement and an invitation confirmation. It has not yet reached the intended automatic office discovery and acceptance experience. Do not tell ordinary officers that this step is already automatic.

A queued item has not been delivered. “Sent” means the relay holds it, “Delivered” means the recipient computer collected it, “Opened” means the receiving application verified it, and “Accepted” records the receiving person’s response. Check the status and any error, and use Check now or the existing retry action after connectivity returns. Keep the same queued package when retrying rather than creating duplicate correspondence.

There is no direct Police or DPP Postbox path to Prisons. Continue the institution’s lawful correspondence and judicial instrument procedures. The current local demonstration completed Police referral, DPP inquiry instructions and resubmission into the same file. Prisons separately received a signed fictional court order and returned its receipt and clarification report through sealed files. These are separate institutional matters.

## Assist and spoken statements

DPP Assist is optional and starts off. An administrator chooses an existing supported provider, configures access and acknowledges where the material is sent. A subscription to ChatGPT or Codex does not supply an API key. Online providers may charge separately. Use only an institutionally authorised configuration.

Assist can help summarise a file, compare accounts, identify gaps and prepare drafts. Check every statement against the actual file and verify legal sources. Treat uncertainty as uncertainty. A generated answer cannot decide guilt or authorise prosecution, detention or release. Continue ordinary work when the provider is unavailable. Live inference is not verified for this handover.

Police’s spoken statement panel records audio and can write draft words locally with the separately downloaded Whisper model. Read the result against the recording, correct it and save it under the correct witness and investigation. Keep the original recording. Downloading the model needs connectivity; transcription then runs on the computer. A synthetic English sample has been transcribed in acceptance. Physical microphone, French and Swahili accuracy still require testing at the office.

Prisons has no general generative AI assistant. Sentence calculations and obligation notices use recorded facts and rules.

## Papers and filing

Keep received documents with the relevant institutional record. Check names, references, dates, authority, wording and officer attribution before issue. PDF and Word export are available; use the preview to review the paper.

An issued paper stays preserved. If it needs correction, use the existing correction or superseding paper process and retain both versions. Do not overwrite the earlier file or verification code. A prosecution paper does not amend a court record on its own.

The [sample paperwork](samples/README.md) is fictional and must never be used as a live instrument. Native printing and final layout in Microsoft Word still require review on the client’s equipment.

## Back up and recover

Arrange encrypted backups through the existing backup controls and the institution’s approved storage. Keep the institution’s recovery phrase securely and separately from the computer. Without it, an encrypted backup may be unrecoverable.

Before an update, make a backup and verify it. A records folder is a recovery copy, not a shared live database. Do not put SQLite on a network share or operate independent copies as if they were synchronised.

For a replacement computer, use the application’s Restore route and the proper phrase. Keep the original data until restored records and attachments have been checked. A replacement computer needs its own licence activation; do not copy licence credentials between computers.

## Licensing and support

The local trial is 30 days from its original commencement. Reinstalling does not start a new trial. Records remain available when the trial ends; services through Pleadli require the appropriate licence. The administrator can review the application’s licence page and the institution’s agreement.

For support, contact [pleadli@pleadli.com](mailto:pleadli@pleadli.com) or +256 772 591 289. Give the application name, version and a plain description of the problem. Keep confidential case material and sign in secrets out of ordinary support messages. Use the application’s existing diagnostic and support controls where appropriate.

The [release notes](../../releases/0.1.6.md) describe the candidate and its current limitations.

## Included demonstration

CRB 016/2026 and DEMO/016/2026 show the Police to DPP referral, inquiry and resubmission. The inquiry letter and screen captures are included. Ownership verification remains outstanding; the witness does not identify the rider. The Prisons example concerns Agnes Nabirye in the existing fictional prison. See communication-evidence.json and prisons-communication-evidence.json for the application identifiers and recorded outcomes. All sample people, offices and proceedings are fictional.

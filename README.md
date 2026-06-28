# therapy_hour

## Project Title
therapy_hour

## Project Description
therapy_hour is a Soroban smart contract that records anonymous mental-health therapy sessions on Stellar. Each booking captures who the patient and therapist were, the scheduled slot, and (after the session) a 1-10 mood rating that lives on the session record rather than on the patient's identity. The contract replaces ad-hoc spreadsheets and untrusted third-party schedulers with an immutable, publicly auditable ledger of care delivered — without ever moving real XLM or other tokens, keeping the data layer permissionless and the cost of each booking effectively zero.

## Project Vision
The long-term vision is to give mental-health providers a tamper-proof log of clinical hours that regulators, insurers, and grant programs can verify directly on chain, while patients retain a verifiable, anonymous footprint of their care journey. By building the bookkeeping layer on Stellar/Soroban, the project can be deployed anywhere in the world with no banking integration, and aggregated by public-health researchers to surface population-level mood trends without ever identifying individuals.

## Key Features
- **Slot booking with double-booking protection** — `book_hour` records a unique `hour_id`, prevents the same therapist from being booked twice in the same `slot`, and requires the patient to authenticate the booking.
- **Anonymous outcome capture** — `complete_hour` lets the assigned therapist record a 1-10 `mood_rating` against the session (not against the patient) and transitions the session to `Completed`.
- **Cancellable appointments** — either the patient or the therapist can call `cancel_hour` to free the slot for someone else.
- **Aggregate counters** — read-only `patient_hours` and `therapist_load` return the total hours booked per patient and per therapist for dashboards and audits.
- **Lightweight, on-chain only** — no token transfers, no off-chain oracle; the whole flow settles in a handful of Soroban `require_auth`-guarded function calls.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** healthcare dApp — see `contracts/therapy_hour/src/lib.rs` for the full therapy_hour business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CCNEULCJJZEVQUN54TPQJGTTN53SQX5YGCFJCGTRA7OGQEZIXQN7FICP`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/a32876f858422dcb374abf9475a694b0ccf2ca79578b2e258d10e50300f2d394`

## Future Scope
- **Recurring sessions** — add a `recurrence` field so weekly or monthly therapy can be booked in a single transaction.
- **On-chain therapist registry** — verify `therapist` addresses against a credential NFT issued by a recognized licensing body.
- **Aggregated mood analytics** — emit events for every `complete_hour` so off-chain indexers can compute population-level well-being trends while keeping the rating itself anonymous.
- **Optional fee in stablecoins** — let patients pay therapists in USDC on Stellar, settling the actual session cost while the existing flow continues to record the clinical hour.
- **Mobile-friendly frontend** — a Freighter-connected React UI for patients to pick a slot and for therapists to close the session and record the mood rating.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `therapy_hour` (healthcare)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet

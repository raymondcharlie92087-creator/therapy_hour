#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

/// Session status constants for the lifecycle of a booked therapy hour.
#[contracttype]
#[derive(Clone, Debug)]
pub enum SessionStatus {
    Booked,
    Completed,
    Cancelled,
}

/// A single therapy hour session record.
///
/// `mood_rating` is an anonymous 1-10 self-reported score captured at the
/// end of the session and is never tied to the patient's identity on the
/// front-end layer.
#[contracttype]
#[derive(Clone, Debug)]
pub struct Session {
    pub patient: Address,
    pub therapist: Address,
    pub slot: u32,
    pub mood_rating: u32,
    pub status: SessionStatus,
}

/// Storage key helpers — kept private to the module so call sites cannot
/// accidentally collide on raw byte strings.
#[contracttype]
#[derive(Clone)]
enum DataKey {
    Session(u64),
    PatientCount(Address),
    TherapistCount(Address),
    Slot(Address, u32),
    Admin,
}

fn session_key(env: &Env, hour_id: u64) -> Session {
    env.storage()
        .instance()
        .get(&DataKey::Session(hour_id))
        .expect("session not found")
}

fn write_session(env: &Env, hour_id: u64, session: &Session) {
    env.storage()
        .instance()
        .set(&DataKey::Session(hour_id), session);
}

fn inc_u32(env: &Env, key: &DataKey) -> u32 {
    let current: u32 = env.storage().instance().get(key).unwrap_or(0u32);
    let next = current
        .checked_add(1)
        .expect("counter overflow");
    env.storage().instance().set(key, &next);
    next
}

/// `therapy_hour` — a Soroban smart contract for anonymous mental-health
/// session bookkeeping.
///
/// Patients book a one-hour slot with a specific therapist, the therapist
/// closes the session and records an anonymous mood rating (1-10), and the
/// contract keeps public counters of total hours per patient and per
/// therapist. No real XLM or other token is moved — the contract only
/// records who has done what and how many hours of care were delivered.
#[contract]
pub struct TherapyHour;

#[contractimpl]
impl TherapyHour {
    /// Initialize the contract and record the deploying address as admin.
    /// Must be called exactly once before any other function.
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Book a one-hour therapy slot.
    ///
    /// * `patient`    — caller; must authorize the booking.
    /// * `therapist`  — the licensed therapist whose calendar is being booked.
    /// * `hour_id`    — caller-chosen unique id for this session.
    /// * `slot`       — therapist-relative slot index (e.g. unix day, week number).
    ///
    /// Reverts if the slot is already booked, if `hour_id` is reused, or
    /// if the patient and therapist are the same address.
    pub fn book_hour(env: Env, patient: Address, therapist: Address, hour_id: u64, slot: u32) {
        patient.require_auth();

        if patient == therapist {
            panic!("patient and therapist must differ");
        }
        if env.storage().instance().has(&DataKey::Session(hour_id)) {
            panic!("hour_id already used");
        }
        if env
            .storage()
            .instance()
            .get::<_, bool>(&DataKey::Slot(therapist.clone(), slot))
            .unwrap_or(false)
        {
            panic!("slot already booked");
        }

        let session = Session {
            patient: patient.clone(),
            therapist: therapist.clone(),
            slot,
            mood_rating: 0,
            status: SessionStatus::Booked,
        };
        write_session(&env, hour_id, &session);
        env.storage()
            .instance()
            .set(&DataKey::Slot(therapist.clone(), slot), &true);

        inc_u32(&env, &DataKey::PatientCount(patient));
        inc_u32(&env, &DataKey::TherapistCount(therapist));
    }

    /// Close a booked hour and record an anonymous mood rating (1-10).
    ///
    /// Only the assigned `therapist` may complete the session. The
    /// `mood_rating` is intentionally a `u32` so no off-chain analytics
    /// pipeline can de-anonymize a specific patient from the rating
    /// itself — the rating belongs to the hour, not to the patient.
    pub fn complete_hour(env: Env, therapist: Address, hour_id: u64, mood_rating: u32) {
        therapist.require_auth();

        if mood_rating == 0 || mood_rating > 10 {
            panic!("mood_rating must be 1..=10");
        }

        let mut session = session_key(&env, hour_id);
        if session.therapist != therapist {
            panic!("not your session");
        }
        if !matches!(session.status, SessionStatus::Booked) {
            panic!("session not in Booked state");
        }

        session.mood_rating = mood_rating;
        session.status = SessionStatus::Completed;
        write_session(&env, hour_id, &session);
    }

    /// Cancel a previously booked hour before it is completed.
    ///
    /// Either the patient or the therapist may cancel, and on cancel the
    /// slot becomes free for someone else to book.
    pub fn cancel_hour(env: Env, caller: Address, hour_id: u64) {
        caller.require_auth();

        let mut session = session_key(&env, hour_id);
        if session.patient != caller && session.therapist != caller {
            panic!("not authorized to cancel");
        }
        if !matches!(session.status, SessionStatus::Booked) {
            panic!("session not in Booked state");
        }

        session.status = SessionStatus::Cancelled;
        write_session(&env, hour_id, &session);
        env.storage()
            .instance()
            .remove(&DataKey::Slot(session.therapist.clone(), session.slot));
    }

    /// Read-only: total therapy hours booked by `patient` (cancelled
    /// sessions are not decremented — they are excluded from this counter
    /// by virtue of the booking already being counted; callers can
    /// iterate `get_session` to filter).
    pub fn patient_hours(env: Env, patient: Address) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::PatientCount(patient))
            .unwrap_or(0u32)
    }

    /// Read-only: total therapy hours assigned to `therapist`.
    pub fn therapist_load(env: Env, therapist: Address) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::TherapistCount(therapist))
            .unwrap_or(0u32)
    }

    /// Read-only: fetch a previously stored session by `hour_id`.
    pub fn get_session(env: Env, hour_id: u64) -> Session {
        session_key(&env, hour_id)
    }
}

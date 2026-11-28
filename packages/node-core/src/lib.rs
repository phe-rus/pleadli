//! What every Pleadli node needs to keep its data safe at rest, shared so a fix
//! to it is made once: the keys (`keys`) and the sealed document vault
//! (`vault`), the safe start of a database (`db`) and the tamper-evident audit
//! trail (`audit`), and paper that can be checked once printed (`paper`). Each application decides its own name in the keystore and its own
//! database; nothing here knows about a court, a prison or a police station.

#[cfg(feature = "ai")]
pub mod ai;
#[cfg(feature = "ai")]
pub mod local_ai;
pub mod audit;
#[cfg(feature = "backup")]
pub mod backup;
pub mod db;
#[cfg(feature = "diagnostics")]
pub mod diagnostics;
pub mod downloads;
#[cfg(feature = "extensions")]
pub mod extensions;
pub mod save_grants;
pub mod keys;
#[cfg(feature = "lan")]
pub mod lan;
pub mod office;
#[cfg(feature = "orchestra")]
pub mod orchestra;
pub mod paper;
#[cfg(feature = "records")]
pub mod records;
#[cfg(feature = "records")]
pub mod library_fs;
#[cfg(feature = "records")]
pub mod records_db;
pub mod site;
pub mod timezone;
#[cfg(feature = "hub")]
pub mod hub;
#[cfg(feature = "postbox")]
pub mod postbox;
#[cfg(feature = "speech")]
pub mod speech;
#[cfg(feature = "backup")]
pub mod snapshot;
#[cfg(feature = "storage")]
pub mod storage;
pub mod vault;

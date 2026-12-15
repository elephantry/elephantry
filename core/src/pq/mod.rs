mod result;
mod r#type;

pub use result::*;
pub use r#type::*;

pub use libpq::state;

pub type Format = libpq::Format;
pub type Oid = libpq::Oid;
#[cfg(feature = "pg19")]
pub type Oid8 = libpq::Oid8;
pub type State = libpq::State;

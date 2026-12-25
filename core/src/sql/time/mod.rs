#[cfg(feature = "chrono")]
mod chrono;
#[cfg(feature = "jiff")]
mod jiff;
#[cfg(feature = "time")]
mod std;
#[cfg(feature = "temporal")]
mod temporal;

pub use std::*;

fn parse_timetz<'a, T: crate::FromSql>(
    ty: &crate::pq::Type,
    raw: Option<&'a str>,
) -> crate::Result<(&'a str, String)> {
    let value = crate::from_sql::not_null(raw)?;

    let x = value.find(['+', '-']).ok_or_else(|| T::error(ty, raw))?;

    let time = &value[0..x];

    let mut tz = value[x..].to_string();

    if tz.len() == 3 {
        tz.push_str("00");
    }

    Ok((time, tz))
}

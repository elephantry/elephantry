#[cfg(feature = "chrono")]
mod chrono;
#[cfg(feature = "jiff")]
mod jiff;
#[cfg(feature = "temporal")]
mod temporal;

/**
 * Rust type for
 * [time](https://www.postgresql.org/docs/current/datatype-datetime.html).
 */
#[cfg(feature = "time")]
pub type Time = time::Time;
#[cfg(feature = "time")]
pub type Timezone = time::UtcOffset;
/**
 * Rust type for
 * [timetz](https://www.postgresql.org/docs/current/datatype-datetime.html).
 */
#[cfg(feature = "time")]
pub type TimeTz = (Time, Timezone);

#[cfg(feature = "time")]
impl crate::ToSql for Time {
    fn ty(&self) -> crate::pq::Type {
        crate::pq::types::TIME
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1235
     */
    fn to_text(&self) -> crate::Result<Option<String>> {
        self.to_string().to_text()
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1281
     */
    fn to_binary(&self) -> crate::Result<Option<Vec<u8>>> {
        let usecs = i64::from(self.hour()) * 60 * 60 * 1_000_000
            + i64::from(self.minute()) * 60 * 1_000_000
            + i64::from(self.second()) * 1_000_000
            + i64::from(self.millisecond()) * 1_000
            + i64::from(self.microsecond());

        let mut buf = Vec::new();
        crate::to_sql::write_i64(&mut buf, usecs)?;

        Ok(Some(buf))
    }
}

#[cfg(feature = "time")]
impl crate::FromSql for Time {
    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1170
     */
    fn from_text(ty: &crate::pq::Type, raw: Option<&str>) -> crate::Result<Self> {
        let format = time::macros::format_description!("[hour]:[minute]:[second]");
        Time::parse(crate::from_sql::not_null(raw)?, &format).map_err(|_| Self::error(ty, raw))
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1255
     */
    fn from_binary(ty: &crate::pq::Type, raw: Option<&[u8]>) -> crate::Result<Self> {
        let usec = i64::from_binary(ty, raw)?;

        Ok(Time::MIDNIGHT + time::Duration::microseconds(usec))
    }
}

#[cfg(feature = "time")]
impl crate::entity::Simple for Time {}

#[cfg(feature = "time")]
impl crate::ToSql for TimeTz {
    fn ty(&self) -> crate::pq::Type {
        crate::pq::types::TIMETZ
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L2006
     */
    fn to_text(&self) -> crate::Result<Option<String>> {
        format!("{}{}", self.0, self.1).to_text()
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L2063
     */
    fn to_binary(&self) -> crate::Result<Option<Vec<u8>>> {
        let mut buf = self.0.to_binary()?.unwrap();

        crate::to_sql::write_i32(&mut buf, -self.1.whole_seconds())?;

        Ok(Some(buf))
    }
}

#[cfg(feature = "time")]
impl crate::FromSql for TimeTz {
    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1971
     */
    fn from_text(ty: &crate::pq::Type, raw: Option<&str>) -> crate::Result<Self> {
        let (time, tz) = parse_timetz::<Self>(ty, raw)?;

        let time_format = time::macros::format_description!("[hour]:[minute]:[second]");
        let tz_format = time::macros::format_description!("[offset_hour][offset_minute]");

        Ok((
            Time::parse(time, &time_format).map_err(|_| Self::error(ty, raw))?,
            Timezone::parse(&tz.replace(':', ""), &tz_format).map_err(|_| Self::error(ty, raw))?,
        ))
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L2027
     */
    fn from_binary(ty: &crate::pq::Type, raw: Option<&[u8]>) -> crate::Result<Self> {
        let mut buf = crate::from_sql::not_null(raw)?;
        let time = crate::from_sql::read_i64(&mut buf)?;
        let zone = crate::from_sql::read_i32(&mut buf)?;

        Ok((
            Time::MIDNIGHT + time::Duration::microseconds(time),
            Timezone::from_whole_seconds(-zone).map_err(|_| Self::error(ty, raw))?,
        ))
    }
}

#[cfg(feature = "time")]
impl crate::entity::Simple for TimeTz {}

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

#[cfg(all(test, feature = "time"))]
mod test {
    crate::testing::convertion! {
        sql_type: time,
        rust_type: crate::Time,
        tests: [
            ("'00:00:00'", crate::Time::MIDNIGHT),
            ("'01:02:03'", time::macros::time!(01:02:03)),
        ],
    }

    crate::testing::convertion! {
        sql_type: timetz,
        rust_type: crate::TimeTz,
        tests: [
            (
                "'00:00:00+0000'",
                (crate::Time::MIDNIGHT, crate::Timezone::UTC)
            ),
            (
                "'01:02:03+0200'",
                (time::macros::time!(01:02:03), time::macros::offset!(+2))
            ),
        ],
    }
}

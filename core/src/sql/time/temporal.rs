impl crate::ToSql for temporal::PlainTime {
    fn ty(&self) -> crate::pq::Type {
        crate::pq::types::TIME
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1235
     */
    fn to_text(&self) -> crate::Result<Option<String>> {
        self.to_ixdtf_string(temporal::options::ToStringRoundingOptions::default())
            .map_err(|e| self.error(&e.to_string()))?
            .to_text()
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1281
     */
    fn to_binary(&self) -> crate::Result<Option<Vec<u8>>> {
        let usecs = i64::from(self.hour()) * 60 * 60 * 1_000_000
            + i64::from(self.minute()) * 60 * 1_000_000
            + i64::from(self.second()) * 1_000_000
            + i64::from(self.nanosecond()) / 1_000;

        let mut buf = Vec::new();
        crate::to_sql::write_i64(&mut buf, usecs)?;

        Ok(Some(buf))
    }
}

impl crate::FromSql for temporal::PlainTime {
    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1170
     */
    fn from_text(ty: &crate::pq::Type, raw: Option<&str>) -> crate::Result<Self> {
        Self::from_utf8(crate::from_sql::not_null(raw)?.as_bytes())
            .map_err(|_| Self::error(ty, raw))
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1255
     */
    fn from_binary(ty: &crate::pq::Type, raw: Option<&[u8]>) -> crate::Result<Self> {
        let usec = i64::from_binary(ty, raw)?;

        let duration = temporal::Duration::new(0, 0, 0, 0, 0, 0, 0, 0, usec.into(), 0)
            .map_err(|_| Self::error(ty, raw))?;

        Self::default()
            .add(&duration)
            .map_err(|_| Self::error(ty, raw))
    }
}

impl crate::entity::Simple for temporal::PlainTime {}

pub type TimeTz = (temporal::PlainTime, temporal::UtcOffset);

impl crate::ToSql for TimeTz {
    fn ty(&self) -> crate::pq::Type {
        crate::pq::types::TIMETZ
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L2006
     */
    fn to_text(&self) -> crate::Result<Option<String>> {
        let time = self
            .0
            .to_ixdtf_string(temporal::options::ToStringRoundingOptions::default())
            .map_err(|e| self.error(&e.to_string()))?;
        let offset = self.1.to_string();

        format!("{time}{offset}").to_text()
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L2063
     */
    fn to_binary(&self) -> crate::Result<Option<Vec<u8>>> {
        let mut buf = self.0.to_binary()?.unwrap();

        crate::to_sql::write_i32(&mut buf, -self.1.minutes() as i32 * 60)?;

        Ok(Some(buf))
    }
}

impl crate::FromSql for TimeTz {
    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L1971
     */
    fn from_text(ty: &crate::pq::Type, raw: Option<&str>) -> crate::Result<Self> {
        let value = crate::from_sql::not_null(raw)?;

        let x = value.find(['+', '-']).ok_or_else(|| Self::error(ty, raw))?;

        let time = temporal::PlainTime::from_utf8(value[0..x].as_bytes())
            .map_err(|_| Self::error(ty, raw))?;

        let mut tz = value[x..].to_string();

        if tz.len() == 3 {
            tz.push_str("00");
        }

        let timezone = tz.parse().map_err(|_| Self::error(ty, raw))?;

        Ok((time, timezone))
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L2027
     */
    fn from_binary(ty: &crate::pq::Type, raw: Option<&[u8]>) -> crate::Result<Self> {
        let mut buf = crate::from_sql::not_null(raw)?;
        let time = crate::from_sql::read_i64(&mut buf)?;
        let zone = crate::from_sql::read_i32(&mut buf)?;

        let duration = temporal::Duration::new(0, 0, 0, 0, 0, 0, 0, 0, time.into(), 0)
            .map_err(|_| Self::error(ty, raw))?;

        let time = temporal::PlainTime::default()
            .add(&duration)
            .map_err(|_| Self::error(ty, raw))?;

        Ok((time, temporal::UtcOffset::from_minutes(-(zone / 60) as i16)))
    }
}

impl crate::entity::Simple for TimeTz {}

#[cfg(test)]
mod test {
    crate::testing::convertion! {
        sql_type: time,
        rust_type: temporal::PlainTime,
        tests: [
            ("'00:00:00'", temporal::PlainTime::default()),
            (
                "'01:02:03'",
                temporal::PlainTime::new(1, 2, 3, 0, 0, 0).unwrap()
            ),
        ],
    }

    crate::testing::convertion! {
        sql_type: timetz,
        rust_type: (temporal::PlainTime, temporal::UtcOffset),
        tests: [
            (
                "'00:00:00+0000'",
                (
                    temporal::PlainTime::default(),
                    temporal::UtcOffset::default(),
                )
            ),
            (
                "'01:02:03+0200'",
                (
                    temporal::PlainTime::new(1, 2, 3, 0, 0, 0).unwrap(),
                    temporal::UtcOffset::from_minutes(2 * 60),
                )
            ),
        ],
    }
}

impl crate::ToSql for temporal::ZonedDateTime {
    fn ty(&self) -> crate::pq::Type {
        crate::pq::types::TIMESTAMPTZ
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/timestamp.c#L756
     */
    fn to_text(&self) -> crate::Result<Option<String>> {
        let s = format!(
            "{}-{}-{} {}:{}:{}{}",
            self.year(),
            self.month(),
            self.day(),
            self.hour(),
            self.minute(),
            self.second(),
            self.offset(),
        );

        s.to_text()
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/timestamp.c#L818
     */
    fn to_binary(&self) -> crate::Result<Option<Vec<u8>>> {
        self.to_plain_date_time().to_binary()
    }
}

impl crate::FromSql for temporal::ZonedDateTime {
    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/timestamp.c#L386
     */
    fn from_text(ty: &crate::pq::Type, raw: Option<&str>) -> crate::Result<Self> {
        let s = crate::from_sql::not_null(raw)?;
        let plain = s
            .parse::<temporal::PlainDateTime>()
            .map_err(|_| Self::error(ty, raw))?;

        let time_zone = if let Some(pos) = s.rfind(['+', '-']) {
            s[pos..]
                .parse::<temporal::UtcOffset>()
                .map_err(|_| Self::error(ty, raw))?
                .into()
        } else {
            temporal::TimeZone::utc()
        };

        plain
            .to_zoned_date_time(time_zone, temporal::options::Disambiguation::Compatible)
            .map_err(|_| Self::error(ty, raw))
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/timestamp.c#L784
     */
    fn from_binary(ty: &crate::pq::Type, raw: Option<&[u8]>) -> crate::Result<Self> {
        let plain = temporal::PlainDateTime::from_binary(ty, raw)?;

        plain
            .to_zoned_date_time(
                temporal::TimeZone::utc(),
                temporal::options::Disambiguation::Compatible,
            )
            .map_err(|_| Self::error(ty, raw))
    }
}

impl crate::entity::Simple for temporal::ZonedDateTime {}

#[cfg(test)]
mod test {
    crate::testing::convertion! {
        sql_type: timestamptz,
        rust_type: temporal::ZonedDateTime,
        tests: [(
            "'1970-01-01 00:00:00+00'",
            temporal::ZonedDateTime::try_new_iso(0, temporal::TimeZone::utc()).unwrap(),
        )],
        compare_with: |a, b| a.compare_instant(b) == std::cmp::Ordering::Equal,
    }
}

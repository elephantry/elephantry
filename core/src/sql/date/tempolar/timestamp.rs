impl crate::ToSql for temporal::PlainDateTime {
    fn ty(&self) -> crate::pq::Type {
        crate::pq::types::TIMESTAMP
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/timestamp.c#L206
     */
    fn to_text(&self) -> crate::Result<Option<String>> {
        let s = format!(
            "{}-{}-{} {}:{}:{}",
            self.year(),
            self.month(),
            self.day(),
            self.hour(),
            self.minute(),
            self.second()
        );

        s.to_text()
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/timestamp.c#L265
     */
    fn to_binary(&self) -> crate::Result<Option<Vec<u8>>> {
        let t = super::base_datetime()?
            .until(self, temporal::options::DifferenceSettings::default())?;
        let total = t.total(temporal::options::Unit::Microsecond, None)?;

        let mut buf = Vec::new();
        crate::to_sql::write_i64(&mut buf, total.as_integer_with_truncation())?;

        Ok(Some(buf))
    }
}

impl crate::FromSql for temporal::PlainDateTime {
    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/timestamp.c#L143
     */
    fn from_text(ty: &crate::pq::Type, raw: Option<&str>) -> crate::Result<Self> {
        match crate::from_sql::not_null(raw)?.parse() {
            Ok(date) => Ok(date),
            _ => Err(Self::error(ty, raw)),
        }
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/timestamp.c#L232
     */
    fn from_binary(ty: &crate::pq::Type, raw: Option<&[u8]>) -> crate::Result<Self> {
        let t = i64::from_binary(ty, raw)?;
        let duration = temporal::Duration::new(0, 0, 0, 0, 0, 0, 0, 0, t.into(), 0)?;

        super::base_datetime()?
            .add(&duration, None)
            .map_err(crate::Error::from)
    }
}

impl crate::entity::Simple for temporal::PlainDateTime {}

#[cfg(test)]
mod test {
    crate::testing::convertion! {
        sql_type: timestamp,
        rust_type: temporal::PlainDateTime,
        tests: [(
            "'1970-01-01 00:00:00'",
            temporal::PlainDateTime::new_iso(1970, 1, 1, 0, 0, 0, 0, 0, 0).unwrap(),
        )],
    }
}

mod timestamp;
mod timestamptz;

fn base_date() -> crate::Result<temporal::PlainDate> {
    base_datetime().map(|x| x.to_plain_date())
}

fn base_datetime() -> crate::Result<temporal::PlainDateTime> {
    temporal::PlainDateTime::new_iso(2000, 1, 1, 0, 0, 0, 0, 0, 0).map_err(crate::Error::from)
}

impl crate::ToSql for temporal::PlainDate {
    fn ty(&self) -> crate::pq::Type {
        crate::pq::types::DATE
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L179
     */
    fn to_text(&self) -> crate::Result<Option<String>> {
        self.to_ixdtf_string(temporal::options::DisplayCalendar::Never)
            .to_text()
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L226
     */
    fn to_binary(&self) -> crate::Result<Option<Vec<u8>>> {
        let t = base_date()?.until(self, temporal::options::DifferenceSettings::default())?;

        let mut buf = Vec::new();
        crate::to_sql::write_i32(&mut buf, t.days() as i32)?;

        Ok(Some(buf))
    }
}

impl crate::FromSql for temporal::PlainDate {
    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L114
     */
    fn from_text(ty: &crate::pq::Type, raw: Option<&str>) -> crate::Result<Self> {
        match crate::from_sql::not_null(raw)?.parse() {
            Ok(date) => Ok(date),
            _ => Err(Self::error(ty, raw)),
        }
    }

    /*
     * https://github.com/postgres/postgres/blob/REL_12_0/src/backend/utils/adt/date.c#L204
     */
    fn from_binary(ty: &crate::pq::Type, raw: Option<&[u8]>) -> crate::Result<Self> {
        let t = i32::from_binary(ty, raw)?;
        let duration = temporal::Duration::new(0, 0, 0, t.into(), 0, 0, 0, 0, 0, 0)?;

        base_date()?
            .add(&duration, None)
            .map_err(crate::Error::from)
    }
}

impl crate::entity::Simple for temporal::PlainDate {}

#[cfg(test)]
mod test {
    crate::testing::convertion! {
        sql_type: date,
        rust_type: temporal::PlainDate,
        tests: [
            (
                "'1970-01-01'",
                temporal::PlainDate::try_new_iso(1970, 1, 1).unwrap()
            ),
            (
                "'2010-01-01'",
                temporal::PlainDate::try_new_iso(2010, 1, 1).unwrap()
            ),
            (
                "'2100-12-30'",
                temporal::PlainDate::try_new_iso(2100, 12, 30).unwrap()
            ),
        ],
    }
}

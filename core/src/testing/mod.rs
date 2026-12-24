mod r#fn;
mod macros;

pub use r#fn::Fn;
pub use macros::*;

#[doc(hidden)]
pub fn from_text<T, C>(
    connection: &crate::Connection,
    sql_type: &str,
    tests: &[(&str, T)],
    cmp: C,
) -> crate::Result
where
    T: crate::FromSql + crate::ToSql + std::fmt::Debug,
    C: std::ops::Fn(&T, &T) -> bool,
{
    for (value, expected) in tests {
        let result = connection.execute(&format!("select {value}::{sql_type}"));

        let actual = match result {
            Ok(actual) => actual.get(0).nth::<T>(0),
            Err(err) => {
                panic!("{err}");
            }
        };

        if !cmp(&actual, expected) {
            panic!(
                r"assertion `actual = expected` failed: from_text
   actual: {actual:?}
 expected: {expected:?}"
            );
        }
    }

    Ok(())
}

macro_rules! assert_result {
    ($result:ident, $expected:ident, $test:literal, $cmp:expr) => {
        let actual = match $result {
            Ok(result) => result.get(0),
            Err(err) => panic!("{err}"),
        };

        if !$cmp(&actual, $expected) {
            panic!(
                r"assertion `actual = expected` failed: {}
   actual: {actual:?}
 expected: {:?}",
                $test, $expected
            );
        }
    };
}

#[doc(hidden)]
pub fn from_binary<T, C>(
    connection: &crate::Connection,
    sql_type: &str,
    tests: &[(&str, T)],
    cmp: C,
) -> crate::Result
where
    T: crate::Entity + crate::ToSql + std::fmt::Debug,
    C: std::ops::Fn(&T, &T) -> bool,
{
    for (value, expected) in tests {
        let result = connection.query::<T>(&format!("select {value}::{sql_type}"), &[]);
        assert_result!(result, expected, "from_binary", cmp);
    }

    Ok(())
}

#[doc(hidden)]
pub fn to_text<T, C>(
    connection: &crate::Connection,
    sql_type: &str,
    tests: &[(&str, T)],
    cmp: C,
) -> crate::Result
where
    T: crate::Entity + crate::ToSql + std::fmt::Debug,
    C: std::ops::Fn(&T, &T) -> bool,
{
    let mut connection = connection.clone();
    connection.mode = crate::pq::Format::Text;

    for (_, value) in tests {
        let result = connection.query::<T>(&format!("select $1::{sql_type}"), &[value]);
        assert_result!(result, value, "to_text", cmp);
    }

    Ok(())
}

#[doc(hidden)]
pub fn to_binary<T, C>(
    connection: &crate::Connection,
    sql_type: &str,
    tests: &[(&str, T)],
    cmp: C,
) -> crate::Result
where
    T: crate::Entity + crate::ToSql + std::fmt::Debug,
    C: std::ops::Fn(&T, &T) -> bool,
{
    let mut connection = connection.clone();
    connection.mode = crate::pq::Format::Binary;

    for (_, value) in tests {
        let result = connection.query::<T>(&format!("select $1::{sql_type}"), &[value]);
        assert_result!(result, value, "to_binary", cmp);
    }

    Ok(())
}

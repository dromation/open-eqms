//! One shared encoding of a value, and of the numbers SQLite keeps as signed integers.

use open_eqms_runtime_contracts::{ObjectId, PropertyValue, PropertyValueKind};
use rusqlite::types::Type;
use rusqlite::Row;

/// The six columns of a stored value: kind, text, number, boolean, language, blob.
pub(crate) type Columns<'a> = (
    &'static str,
    Option<&'a str>,
    Option<f64>,
    Option<bool>,
    Option<&'a str>,
    Option<&'a [u8]>,
);

pub(crate) fn kind_name(kind: &PropertyValueKind) -> &'static str {
    match kind {
        PropertyValueKind::Text => "Text",
        PropertyValueKind::LocalizedTextKey => "LocalizedTextKey",
        PropertyValueKind::Number => "Number",
        PropertyValueKind::Boolean => "Boolean",
        PropertyValueKind::DateTime => "DateTime",
        PropertyValueKind::EnumValue => "EnumValue",
        PropertyValueKind::Reference => "Reference",
        PropertyValueKind::AttachmentReference => "AttachmentReference",
        PropertyValueKind::BinaryBlob => "BinaryBlob",
    }
}

/// An error for a column that does not hold what this program writes.
pub(crate) fn unreadable(column: usize, what: impl Into<String>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, Type::Text, what.into().into())
}

pub(crate) fn kind_from(column: usize, name: &str) -> rusqlite::Result<PropertyValueKind> {
    [
        PropertyValueKind::Text,
        PropertyValueKind::LocalizedTextKey,
        PropertyValueKind::Number,
        PropertyValueKind::Boolean,
        PropertyValueKind::DateTime,
        PropertyValueKind::EnumValue,
        PropertyValueKind::Reference,
        PropertyValueKind::AttachmentReference,
        PropertyValueKind::BinaryBlob,
    ]
    .into_iter()
    .find(|kind| kind_name(kind) == name)
    .ok_or_else(|| unreadable(column, format!("unknown value kind: {name}")))
}

/// A value that is one text.
fn text_columns(kind: PropertyValueKind, value: &str) -> Columns<'_> {
    (kind_name(&kind), Some(value), None, None, None, None)
}

pub(crate) fn columns(value: &PropertyValue) -> Columns<'_> {
    match value {
        PropertyValue::Text { value, language } => (
            kind_name(&PropertyValueKind::Text),
            Some(value.as_str()),
            None,
            None,
            language.as_deref(),
            None,
        ),
        PropertyValue::LocalizedTextKey(key) => {
            text_columns(PropertyValueKind::LocalizedTextKey, key)
        }
        PropertyValue::Number(number) => {
            // SQLite keeps no "not a number" and may lose the sign of a zero: both are
            // noted in the text column.
            let note = if number.is_nan() {
                Some("NaN")
            } else if *number == 0.0 && number.is_sign_negative() {
                Some("-0")
            } else {
                None
            };
            (
                kind_name(&PropertyValueKind::Number),
                note,
                Some(*number).filter(|number| !number.is_nan()),
                None,
                None,
                None,
            )
        }
        PropertyValue::Boolean(boolean) => (
            kind_name(&PropertyValueKind::Boolean),
            None,
            None,
            Some(*boolean),
            None,
            None,
        ),
        PropertyValue::DateTime(value) => text_columns(PropertyValueKind::DateTime, value),
        PropertyValue::EnumValue(value) => text_columns(PropertyValueKind::EnumValue, value),
        PropertyValue::Reference(id) => text_columns(PropertyValueKind::Reference, id.as_str()),
        PropertyValue::AttachmentReference(value) => {
            text_columns(PropertyValueKind::AttachmentReference, value)
        }
        PropertyValue::BinaryBlob(bytes) => (
            kind_name(&PropertyValueKind::BinaryBlob),
            None,
            None,
            None,
            None,
            Some(bytes.as_slice()),
        ),
    }
}

/// Reads the value whose six columns start at `at`.
pub(crate) fn value_at(row: &Row<'_>, at: usize) -> rusqlite::Result<PropertyValue> {
    let kind: String = row.get(at)?;
    let text = || -> rusqlite::Result<String> { row.get(at + 1) };
    Ok(match kind_from(at, &kind)? {
        PropertyValueKind::Text => PropertyValue::Text {
            value: text()?,
            language: row.get(at + 4)?,
        },
        PropertyValueKind::LocalizedTextKey => PropertyValue::LocalizedTextKey(text()?),
        PropertyValueKind::Number => {
            let note: Option<String> = row.get(at + 1)?;
            PropertyValue::Number(match note.as_deref() {
                Some("NaN") => f64::NAN,
                Some("-0") => -0.0,
                _ => row.get(at + 2)?,
            })
        }
        PropertyValueKind::Boolean => PropertyValue::Boolean(row.get(at + 3)?),
        PropertyValueKind::DateTime => PropertyValue::DateTime(text()?),
        PropertyValueKind::EnumValue => PropertyValue::EnumValue(text()?),
        PropertyValueKind::Reference => PropertyValue::Reference(ObjectId::new(text()?)),
        PropertyValueKind::AttachmentReference => PropertyValue::AttachmentReference(text()?),
        PropertyValueKind::BinaryBlob => PropertyValue::BinaryBlob(row.get(at + 5)?),
    })
}

/// An unsigned number as SQLite stores it.
pub(crate) fn signed(number: u64) -> rusqlite::Result<i64> {
    i64::try_from(number).map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))
}

/// An optional size as SQLite stores it.
pub(crate) fn size(number: Option<usize>) -> rusqlite::Result<Option<i64>> {
    number.map(|number| signed(number as u64)).transpose()
}

/// A stored integer read back into the type it was written from.
pub(crate) fn unsigned<T: TryFrom<i64>>(row: &Row<'_>, column: usize) -> rusqlite::Result<T> {
    let number: i64 = row.get(column)?;
    T::try_from(number).map_err(|_| unreadable(column, format!("number out of range: {number}")))
}

/// The same for a column that may be empty.
pub(crate) fn optional_size(row: &Row<'_>, column: usize) -> rusqlite::Result<Option<usize>> {
    let number: Option<i64> = row.get(column)?;
    number
        .map(|number| {
            usize::try_from(number)
                .map_err(|_| unreadable(column, format!("number out of range: {number}")))
        })
        .transpose()
}

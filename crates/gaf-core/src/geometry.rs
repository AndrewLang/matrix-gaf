use crate::GafError;

pub(crate) fn validate_finite(values: &[f32]) -> Result<(), GafError> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(GafError::invalid_argument("geometry values must be finite"))
    }
}

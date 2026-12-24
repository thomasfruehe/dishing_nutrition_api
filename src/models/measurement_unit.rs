use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct MeasurementUnit {
    pub id: u64,
    pub name: String,
    pub us_customary_unit: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

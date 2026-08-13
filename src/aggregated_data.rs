use serde::Deserialize;

#[derive(Deserialize)]
pub struct AggregatedData {
    pub rpm: f64,
    pub fuel_flow: f64,
    pub shaft_power: f64,
    pub engine_load: f64,
    pub exhaust_temp: f64,
}
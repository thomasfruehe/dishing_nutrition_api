use std::collections::HashMap;

pub struct UnitConversionService;

impl UnitConversionService {
    fn conversion_map() -> HashMap<&'static str, HashMap<&'static str, f64>> {
        let mut map: HashMap<&str, HashMap<&str, f64>> = HashMap::new();

        let mut cups = HashMap::new();
        cups.insert("ml", 236.588);
        cups.insert("liters", 0.236588);
        map.insert("cups", cups);

        let mut tablespoons = HashMap::new();
        tablespoons.insert("ml", 14.787);
        tablespoons.insert("liters", 0.014787);
        map.insert("tablespoons", tablespoons);

        let mut ounces = HashMap::new();
        ounces.insert("grams", 28.3495);
        map.insert("ounces", ounces);

        let mut teaspoons = HashMap::new();
        teaspoons.insert("ml", 4.929);
        map.insert("teaspoons", teaspoons);

        let mut pounds = HashMap::new();
        pounds.insert("grams", 453.592);
        pounds.insert("kilograms", 0.453592);
        map.insert("pounds", pounds);

        let mut fluid_ounces = HashMap::new();
        fluid_ounces.insert("ml", 29.5735);
        map.insert("fluid ounces", fluid_ounces);

        let mut ml = HashMap::new();
        ml.insert("cups", 0.00422675);
        ml.insert("tablespoons", 0.067628);
        ml.insert("teaspoons", 0.202884);
        ml.insert("fluid ounces", 0.033814);
        map.insert("ml", ml);

        let mut liters = HashMap::new();
        liters.insert("cups", 4.22675);
        liters.insert("tablespoons", 67.628);
        map.insert("liters", liters);

        let mut grams = HashMap::new();
        grams.insert("ounces", 0.035274);
        grams.insert("pounds", 0.00220462);
        map.insert("grams", grams);

        let mut kilograms = HashMap::new();
        kilograms.insert("pounds", 2.20462);
        map.insert("kilograms", kilograms);

        map
    }

    pub fn convert(quantity: f64, from_unit: &str, to_unit: &str) -> Result<ConversionResult, String> {
        let map = Self::conversion_map();

        let conversions = map
            .get(from_unit)
            .ok_or_else(|| format!("Unsupported conversion from '{from_unit}' to '{to_unit}'"))?;

        let factor = conversions
            .get(to_unit)
            .ok_or_else(|| format!("Unsupported conversion from '{from_unit}' to '{to_unit}'"))?;

        let result = (quantity * factor * 100.0).round() / 100.0;

        Ok(ConversionResult {
            quantity: result,
            unit: to_unit.to_owned(),
        })
    }
}

#[derive(Debug)]
pub struct ConversionResult {
    pub quantity: f64,
    pub unit: String,
}

#[cfg(test)]
mod tests {
    use super::UnitConversionService;

    // -- Volume: US customary to metric --

    #[test]
    fn converts_cups_to_ml() {
        let result = UnitConversionService::convert(2.0, "cups", "ml").unwrap();
        assert_eq!(result.quantity, 473.18);
        assert_eq!(result.unit, "ml");
    }

    #[test]
    fn converts_cups_to_liters() {
        let result = UnitConversionService::convert(4.0, "cups", "liters").unwrap();
        assert_eq!(result.quantity, 0.95);
        assert_eq!(result.unit, "liters");
    }

    #[test]
    fn converts_tablespoons_to_ml() {
        let result = UnitConversionService::convert(3.0, "tablespoons", "ml").unwrap();
        assert_eq!(result.quantity, 44.36);
    }

    #[test]
    fn converts_tablespoons_to_liters() {
        let result = UnitConversionService::convert(10.0, "tablespoons", "liters").unwrap();
        assert_eq!(result.quantity, 0.15);
    }

    #[test]
    fn converts_teaspoons_to_ml() {
        let result = UnitConversionService::convert(5.0, "teaspoons", "ml").unwrap();
        assert_eq!(result.quantity, 24.65);
    }

    #[test]
    fn converts_fluid_ounces_to_ml() {
        let result = UnitConversionService::convert(8.0, "fluid ounces", "ml").unwrap();
        assert_eq!(result.quantity, 236.59);
    }

    // -- Volume: metric to US customary --

    #[test]
    fn converts_ml_to_cups() {
        let result = UnitConversionService::convert(500.0, "ml", "cups").unwrap();
        assert_eq!(result.quantity, 2.11);
    }

    #[test]
    fn converts_ml_to_tablespoons() {
        let result = UnitConversionService::convert(100.0, "ml", "tablespoons").unwrap();
        assert_eq!(result.quantity, 6.76);
    }

    #[test]
    fn converts_ml_to_teaspoons() {
        let result = UnitConversionService::convert(15.0, "ml", "teaspoons").unwrap();
        assert_eq!(result.quantity, 3.04);
    }

    #[test]
    fn converts_ml_to_fluid_ounces() {
        let result = UnitConversionService::convert(250.0, "ml", "fluid ounces").unwrap();
        assert_eq!(result.quantity, 8.45);
    }

    #[test]
    fn converts_liters_to_cups() {
        let result = UnitConversionService::convert(1.0, "liters", "cups").unwrap();
        assert_eq!(result.quantity, 4.23);
    }

    #[test]
    fn converts_liters_to_tablespoons() {
        let result = UnitConversionService::convert(1.0, "liters", "tablespoons").unwrap();
        assert_eq!(result.quantity, 67.63);
    }

    // -- Weight: US customary to metric --

    #[test]
    fn converts_ounces_to_grams() {
        let result = UnitConversionService::convert(4.0, "ounces", "grams").unwrap();
        assert_eq!(result.quantity, 113.4);
    }

    #[test]
    fn converts_pounds_to_grams() {
        let result = UnitConversionService::convert(2.0, "pounds", "grams").unwrap();
        assert_eq!(result.quantity, 907.18);
    }

    #[test]
    fn converts_pounds_to_kilograms() {
        let result = UnitConversionService::convert(5.0, "pounds", "kilograms").unwrap();
        assert_eq!(result.quantity, 2.27);
    }

    // -- Weight: metric to US customary --

    #[test]
    fn converts_grams_to_ounces() {
        let result = UnitConversionService::convert(100.0, "grams", "ounces").unwrap();
        assert_eq!(result.quantity, 3.53);
    }

    #[test]
    fn converts_grams_to_pounds() {
        let result = UnitConversionService::convert(500.0, "grams", "pounds").unwrap();
        assert_eq!(result.quantity, 1.1);
    }

    #[test]
    fn converts_kilograms_to_pounds() {
        let result = UnitConversionService::convert(1.0, "kilograms", "pounds").unwrap();
        assert_eq!(result.quantity, 2.2);
    }

    // -- Edge cases --

    #[test]
    fn converts_zero_quantity() {
        let result = UnitConversionService::convert(0.0, "cups", "ml").unwrap();
        assert_eq!(result.quantity, 0.0);
    }

    #[test]
    fn converts_fractional_quantity() {
        let result = UnitConversionService::convert(0.5, "cups", "ml").unwrap();
        assert_eq!(result.quantity, 118.29);
    }

    #[test]
    fn rounds_to_two_decimal_places() {
        // 1 cup = 236.588 ml, verify rounding
        let result = UnitConversionService::convert(1.0, "cups", "ml").unwrap();
        assert_eq!(result.quantity, 236.59);
    }

    // -- Error cases --

    #[test]
    fn returns_error_for_unsupported_from_unit() {
        let result = UnitConversionService::convert(1.0, "gallons", "ml");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Unsupported conversion from 'gallons' to 'ml'");
    }

    #[test]
    fn returns_error_for_unsupported_to_unit() {
        let result = UnitConversionService::convert(1.0, "cups", "gallons");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Unsupported conversion from 'cups' to 'gallons'");
    }

    #[test]
    fn returns_error_for_unsupported_conversion_pair() {
        // cups can't convert directly to grams (volume to weight)
        let result = UnitConversionService::convert(1.0, "cups", "grams");
        assert!(result.is_err());
    }

    #[test]
    fn returns_error_for_empty_unit_strings() {
        let result = UnitConversionService::convert(1.0, "", "ml");
        assert!(result.is_err());
    }
}

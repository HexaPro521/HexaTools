//! Measures. Each is worth so many of the first one of its group.

pub struct Group {
    pub name: &'static str,
    pub units: &'static [(&'static str, f64)],
}
const fn g(name: &'static str, units: &'static [(&'static str, f64)]) -> Group {
    Group { name, units }
}
const IN: f64 = 0.0254;
const FT: f64 = 0.3048;
const LB: f64 = 0.45359237;
const GAL: f64 = 3.785411784;
const PINT: f64 = 0.56826125;

pub const GROUPS: [Group; 15] = [
    g("Length", &[("metre", 1.0), ("kilometre", 1e3), ("centimetre", 0.01), ("millimetre", 1e-3), ("micrometre", 1e-6), ("nanometre", 1e-9), ("inch", IN), ("foot", FT), ("yard", 0.9144), ("mile", 1609.344), ("nautical mile", 1852.0), ("light year", 9.4607304725808e15)]),
    g("Weight", &[("kilogram", 1.0), ("gram", 1e-3), ("milligram", 1e-6), ("tonne", 1e3), ("pound", LB), ("ounce", LB / 16.0), ("stone", LB * 14.0), ("US ton", LB * 2000.0), ("carat", 2e-4)]),
    // Worked out separately, because their zero points differ.
    g("Temperature", &[("Celsius", 1.0), ("Fahrenheit", 1.0), ("Kelvin", 1.0)]),
    g("Volume", &[("litre", 1.0), ("millilitre", 1e-3), ("cubic metre", 1e3), ("US gallon", GAL), ("US quart", GAL / 4.0), ("US pint", GAL / 8.0), ("US cup", GAL / 16.0), ("US fluid ounce", GAL / 128.0), ("tablespoon (US)", GAL / 256.0), ("teaspoon (US)", GAL / 768.0), ("imperial gallon", PINT * 8.0), ("imperial pint", PINT), ("cubic foot", FT * FT * FT * 1e3), ("cubic inch", IN * IN * IN * 1e3)]),
    g("Area", &[("square metre", 1.0), ("square kilometre", 1e6), ("hectare", 1e4), ("square centimetre", 1e-4), ("square foot", FT * FT), ("square inch", IN * IN), ("acre", 4046.8564224), ("square mile", 1609.344 * 1609.344)]),
    g("Speed", &[("km/h", 1.0 / 3.6), ("m/s", 1.0), ("mph", 0.44704), ("knot", 1852.0 / 3600.0), ("foot per second", FT), ("Mach (at 20 °C)", 343.2)]),
    g("Time", &[("second", 1.0), ("millisecond", 1e-3), ("minute", 60.0), ("hour", 3600.0), ("day", 86400.0), ("week", 604800.0), ("month (average)", 2629746.0), ("year (average)", 31556952.0)]),
    g("Data", &[("byte", 1.0), ("bit", 0.125), ("kB (1000)", 1e3), ("MB (1000)", 1e6), ("GB (1000)", 1e9), ("TB (1000)", 1e12), ("KiB (1024)", 1024.0), ("MiB (1024)", 1048576.0), ("GiB (1024)", 1073741824.0), ("TiB (1024)", 1099511627776.0)]),
    g("Data speed", &[("Mbit/s", 1e6), ("kbit/s", 1e3), ("Gbit/s", 1e9), ("kB/s", 8e3), ("MB/s", 8e6), ("GB/s", 8e9)]),
    g("Energy", &[("joule", 1.0), ("kilojoule", 1e3), ("calorie", 4.184), ("kilocalorie", 4184.0), ("watt hour", 3600.0), ("kilowatt hour", 3.6e6), ("BTU", 1055.05585262), ("electronvolt", 1.602176634e-19)]),
    g("Power", &[("watt", 1.0), ("kilowatt", 1e3), ("megawatt", 1e6), ("horsepower (metric)", 735.49875), ("horsepower (US)", 745.6998715822702), ("BTU per hour", 1055.05585262 / 3600.0)]),
    g("Pressure", &[("bar", 1e5), ("pascal", 1.0), ("hectopascal", 100.0), ("kilopascal", 1e3), ("psi", 6894.757293168), ("atmosphere", 101325.0), ("mmHg", 133.322387415)]),
    g("Force", &[("newton", 1.0), ("kilonewton", 1e3), ("kilogram-force", 9.80665), ("pound-force", LB * 9.80665)]),
    g("Angle", &[("degree", 1.0), ("radian", 57.29577951308232), ("turn", 360.0), ("gradian", 0.9), ("arc minute", 1.0 / 60.0), ("arc second", 1.0 / 3600.0)]),
    // Less is more here, so two of them are turned over.
    g("Fuel use", &[("litres per 100 km", 1.0), ("km per litre", 1.0), ("mpg (US)", 1.0), ("mpg (imperial)", 1.0)]),
];

pub fn convert(group: &Group, x: f64, from: usize, to: usize) -> f64 {
    match group.name {
        "Temperature" => {
            let c = match from {
                0 => x,
                1 => (x - 32.0) / 1.8,
                _ => x - 273.15,
            };
            match to {
                0 => c,
                1 => c * 1.8 + 32.0,
                _ => c + 273.15,
            }
        }
        "Fuel use" => {
            // Litres for 100 km, times this, is 1 unit; it works in both directions.
            const K: [f64; 4] = [0.0, 100.0, 100.0 * GAL / 1.609344, 100.0 * PINT * 8.0 / 1.609344];
            let l = if from == 0 { x } else { K[from] / x };
            if to == 0 { l } else { K[to] / l }
        }
        _ => x * group.units[from].1 / group.units[to].1,
    }
}

/// Grams in one US cup.
pub const CUPS: [(&str, f64); 18] = [
    ("water", 237.0), ("milk", 244.0), ("flour", 120.0), ("wholemeal flour", 113.0), ("sugar", 200.0), ("brown sugar", 213.0), ("icing sugar", 113.0), ("butter", 227.0), ("oil", 198.0), ("honey", 340.0),
    ("rice", 190.0), ("oats", 90.0), ("cocoa", 84.0), ("chopped nuts", 113.0), ("grated cheese", 113.0), ("cream", 227.0), ("yogurt", 227.0), ("salt", 288.0),
];
/// Millilitres in kitchen measures.
pub const SPOONS: [(&str, f64); 6] = [("cup", GAL * 1000.0 / 16.0), ("tablespoon", GAL * 1000.0 / 256.0), ("teaspoon", GAL * 1000.0 / 768.0), ("millilitre", 1.0), ("fluid ounce", GAL * 1000.0 / 128.0), ("gram", 0.0)];

/// Converts a kitchen measure, also between grams and cups of one ingredient.
pub fn cook(x: f64, from: usize, to: usize, cup: f64) -> f64 {
    let per_ml = cup / SPOONS[0].1;
    let ml = if from == 5 { x / per_ml } else { x * SPOONS[from].1 };
    if to == 5 { ml * per_ml } else { ml / SPOONS[to].1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c(group: &str, x: f64, a: &str, b: &str) -> f64 {
        let g = GROUPS.iter().find(|g| g.name == group).unwrap();
        let i = |n: &str| g.units.iter().position(|u| u.0 == n).unwrap_or_else(|| panic!("{n}"));
        convert(g, x, i(a), i(b))
    }
    #[test]
    fn known_conversions() {
        for (g, x, a, b, y) in [
            ("Length", 1.0, "mile", "kilometre", 1.609344), ("Weight", 1.0, "kilogram", "pound", 2.204622622), ("Temperature", 100.0, "Celsius", "Fahrenheit", 212.0),
            ("Temperature", -40.0, "Fahrenheit", "Celsius", -40.0), ("Temperature", 0.0, "Kelvin", "Celsius", -273.15), ("Volume", 1.0, "US gallon", "US cup", 16.0),
            ("Volume", 1.0, "US gallon", "tablespoon (US)", 256.0), ("Area", 1.0, "acre", "square foot", 43560.0), ("Speed", 100.0, "km/h", "mph", 62.137119), ("Data", 1.0, "GiB (1024)", "MB (1000)", 1073.741824),
            ("Data speed", 100.0, "Mbit/s", "MB/s", 12.5), ("Energy", 1.0, "kilowatt hour", "kilojoule", 3600.0), ("Angle", 180.0, "degree", "radian", std::f64::consts::PI), ("Pressure", 1.0, "atmosphere", "psi", 14.6959488),
            ("Fuel use", 5.0, "litres per 100 km", "km per litre", 20.0), ("Fuel use", 30.0, "mpg (US)", "litres per 100 km", 7.840486), ("Fuel use", 10.0, "km per litre", "mpg (US)", 23.52146),
        ] {
            let got = c(g, x, a, b);
            assert!((got - y).abs() < 1e-5 * y.abs().max(1.0), "{x} {a} = {got} {b}");
        }
        // There and back again.
        for g in &GROUPS {
            for a in 0..g.units.len() {
                for b in 0..g.units.len() {
                    let x = convert(g, convert(g, 7.0, a, b), b, a);
                    assert!((x - 7.0).abs() < 1e-6, "{} {} {}", g.name, g.units[a].0, g.units[b].0);
                }
            }
        }
        assert!((cook(1.0, 0, 5, 120.0) - 120.0).abs() < 1e-9 && (cook(60.0, 5, 0, 120.0) - 0.5).abs() < 1e-9 && (cook(1.0, 1, 2, 1.0) - 3.0).abs() < 1e-9);
    }
}

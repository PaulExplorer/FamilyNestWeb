use serde::{ Deserialize, Deserializer, Serialize, Serializer };
use std::{ cmp::Ordering, fmt, str::FromStr };

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum DatePrecision {
    Exact,
    About,
    Before,
    After,
}

impl fmt::Display for DatePrecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let precision_str = match self {
            DatePrecision::Exact => "Nor.",
            DatePrecision::About => "Ab.",
            DatePrecision::Before => "Bef.",
            DatePrecision::After => "Aft.",
        };
        write!(f, "{}", precision_str)
    }
}

impl FromStr for DatePrecision {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Nor." => Ok(DatePrecision::Exact),
            "Ab." => Ok(DatePrecision::About),
            "Bef." => Ok(DatePrecision::Before),
            "Aft." => Ok(DatePrecision::After),
            _ => Err(format!("Invalid DatePrecision value: {}", s)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub struct FlexibleDate {
    pub precision: DatePrecision,
    pub day: u8,
    pub month: u8,
    pub year: i16,
}

impl FlexibleDate {
    pub const MAX: FlexibleDate = FlexibleDate {
        precision: DatePrecision::After,
        day: 31,
        month: 12,
        year: 9999,
    };
}

impl Default for FlexibleDate {
    fn default() -> Self {
        Self {
            precision: DatePrecision::Exact,
            day: 0,
            month: 0,
            year: 0,
        }
    }
}

impl fmt::Display for FlexibleDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}-{}-{}", self.precision, self.year, self.month, self.day)
    }
}

impl Serialize for FlexibleDate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: Serializer {
        serializer.serialize_str(&self.to_string())
    }
}

impl FromStr for FlexibleDate {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() != 2 {
            return Err("Invalid FlexibleDate format".to_string());
        }

        let precision = parts[0].parse::<DatePrecision>()?;
        let date_parts: Vec<&str> = parts[1].split('-').collect();

        let year: i16;
        let month: u8;
        let day: u8;
        if date_parts.len() == 3 {
            year = date_parts[0].parse().map_err(|_| "Invalid year".to_string())?;
            month = date_parts[1].parse().map_err(|_| "Invalid month".to_string())?;
            day = date_parts[2].parse().map_err(|_| "Invalid day".to_string())?;
        } else if date_parts.len() == 4 {
            year = -date_parts[1].parse().map_err(|_| "Invalid year".to_string())?;
            month = date_parts[2].parse().map_err(|_| "Invalid month".to_string())?;
            day = date_parts[3].parse().map_err(|_| "Invalid day".to_string())?;
        } else {
            return Err("Invalid date format".to_string());
        }

        Ok(FlexibleDate {
            precision,
            year,
            month,
            day,
        })
    }
}

impl<'de> Deserialize<'de> for FlexibleDate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: Deserializer<'de> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

impl PartialOrd for FlexibleDate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for FlexibleDate {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare years first
        (
            match self.year.cmp(&other.year) {
                Ordering::Equal => {
                    // Compare months if years are equal
                    match (self.month, other.month) {
                        (0, 0) => Ordering::Equal, // Both months are undefined
                        (0, _) => Ordering::Less, // Self's month is undefined
                        (_, 0) => Ordering::Greater, // Other's month is undefined
                        _ => self.month.cmp(&other.month),
                    }
                }
                order => {
                    return order;
                }
            }
        ).then_with(|| {
            // Compare days if years and months are equal
            match (self.day, other.day) {
                (0, 0) => Ordering::Equal, // Both days are undefined
                (0, _) => Ordering::Less, // Self's day is undefined
                (_, 0) => Ordering::Greater, // Other's day is undefined
                _ => self.day.cmp(&other.day),
            }
        })
    }

    fn min(self, other: Self) -> Self where Self: Sized {
        if self < other { self } else { other }
    }

    fn max(self, other: Self) -> Self where Self: Sized {
        if self > other { self } else { other }
    }

    fn clamp(self, min: Self, max: Self) -> Self where Self: Sized {
        self.min(max).max(min)
    }
}

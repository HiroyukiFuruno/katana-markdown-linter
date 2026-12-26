use serde_json::Value;

const LEVELS: usize = 6;
const STANDARD_GAP: usize = 1;
const UNRESTRICTED: i64 = -1;

pub(crate) struct LineCounts([usize; LEVELS]);

impl Default for LineCounts {
    fn default() -> Self {
        Self([STANDARD_GAP; LEVELS])
    }
}

impl LineCounts {
    pub(crate) fn minimum(key: &str) -> i64 {
        match key {
            "lines_above" | "lines_below" => UNRESTRICTED,
            _ => 0,
        }
    }

    pub(crate) fn parse(key: &str, value: &Value) -> Option<Self> {
        let count = |v: &Value| {
            if v.as_i64() == Some(UNRESTRICTED) && Self::minimum(key) == UNRESTRICTED {
                return Some(0);
            }
            usize::try_from(v.as_u64()?).ok()
        };
        let Value::Array(items) = value else {
            return Some(Self([count(value)?; LEVELS]));
        };
        let mut result = Self::default();
        for (index, item) in items.iter().enumerate() {
            let lines = count(item)?;
            if let Some(gap) = result.0.get_mut(index) {
                *gap = lines;
            }
        }
        Some(result)
    }

    pub(crate) fn at(&self, level: usize) -> usize {
        self.0[level - 1]
    }
}

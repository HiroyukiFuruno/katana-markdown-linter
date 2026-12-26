use std::path::PathBuf;

const DEFAULT_ITERATIONS: usize = 20;
const DEFAULT_SAMPLES: usize = 5;
const DEFAULT_WARMUP: usize = 1;

#[derive(Debug, Clone)]
pub(super) struct Args {
    pub(super) output: PathBuf,
    pub(super) iterations: usize,
    pub(super) samples: usize,
    pub(super) warmup: usize,
}

impl Args {
    pub(super) fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut parsed = Self {
            output: PathBuf::from("tmp/reports/perf-report.json"),
            iterations: DEFAULT_ITERATIONS,
            samples: DEFAULT_SAMPLES,
            warmup: DEFAULT_WARMUP,
        };
        let mut args = args;
        while let Some(arg) = args.next() {
            let value = args
                .next()
                .ok_or_else(|| format!("missing value for {arg}"))?;
            match arg.as_str() {
                "--output" => parsed.output = PathBuf::from(value),
                "--iterations" => parsed.iterations = count(&arg, &value, false)?,
                "--samples" => parsed.samples = count(&arg, &value, false)?,
                "--warmup" => parsed.warmup = count(&arg, &value, true)?,
                _ => return Err(format!("unknown option {arg}")),
            }
        }
        Ok(parsed)
    }

    pub(super) fn scaled(&self, factor: usize) -> Self {
        let mut args = self.clone();
        args.iterations *= factor;
        args
    }
}

fn count(arg: &str, value: &str, allow_zero: bool) -> Result<usize, String> {
    let n = value
        .parse::<usize>()
        .map_err(|err| format!("{arg}: {err}"))?;
    if n == 0 && !allow_zero {
        return Err(format!("{arg} must be positive"));
    }
    Ok(n)
}

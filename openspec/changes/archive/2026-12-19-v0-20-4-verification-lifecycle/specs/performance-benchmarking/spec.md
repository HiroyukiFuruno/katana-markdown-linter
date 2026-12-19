## MODIFIED Requirements

### Requirement: system SHALL provide repeatable performance reports

システムは、Markdown lint / fix performance を比較できる repeatable report を生成しなければならない（SHALL）。

#### Scenario: benchmark report を生成する

- **WHEN** developer が `just bench` を実行する
- **THEN** system は release profile で benchmark runner を実行する
- **THEN** system は `tmp/reports/perf-report.json` を生成する
- **THEN** report は case name、iterations、samples、total milliseconds、mean milliseconds、median milliseconds、min milliseconds、max milliseconds、standard deviation milliseconds を含む

#### Scenario: Verify two rounds independently

- **WHEN** both rounds of the verification cycle complete
- **THEN** each round retains the dogfood, performance and cross-tool JSON reports and the comparison summary
- **AND** the cycle removes only the idle build directory it created

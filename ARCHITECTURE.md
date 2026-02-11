# Distributed Real-Time Satellite OCS/GCS System

A comprehensive Rust framework for simulating a distributed real-time satellite control system with comprehensive metrics tracking, fault injection, and safety interlocks.

## System Overview

This system implements a **Satellite Onboard Control System (OCS)** paired with a **Ground Control Station (GCS)** with full real-time scheduling, fault management, and metrics collection.

### What the System Does

- **Satellite OCS**: Executes periodic sensor tasks, buffers data, compresses/packetizes, and downlinks via visibility windows
- **GCS**: Receives telemetry, decodes packets, detects missing data, schedules command uplinks, and enforces safety interlocks

Everything is **timed, measured (drift/jitter/latency), and logged** with microsecond precision.

---

## Architecture

### Module Structure

```
src/
├── main.rs                 # Entry point: orchestrates OCS and GCS engines
├── common/
│   ├── mod.rs             # Exports: types, metrics, timestamps
│   ├── types.rs           # Tasks, commands, packets, faults, safety configs
│   ├── metrics.rs         # Per-task and system-wide metrics collection
│   └── timestamps.rs      # TimeKeeper for monotonic microsecond timing
│
├── satellite/             # OCS (Student A)
│   ├── mod.rs             # Exports all satellite modules
│   ├── scheduler.rs       # RM/EDF real-time scheduler with preemption
│   ├── buffer.rs          # Bounded telemetry buffer with priority drops
│   ├── downlink.rs        # Visibility window manager + transmission queue
│   ├── faults.rs          # Fault injection (every 60s) + recovery timing
│   ├── logging.rs         # Timestamped event logger
│   └── tasks/
│       ├── mod.rs         # Task executors (thermal, radiation, payload)
│       ├── thermal.rs     # Critical thermal sensor (50ms,  3μs jitter max)
│       ├── radiation.rs   # Radiation sensor  (100ms)
│       ├── payload.rs     # Payload/camera sensor (200ms)
│       ├── compression.rs # Data compression task (75ms)
│       ├── health.rs      # Health monitoring (150ms)
│       └── antenna.rs     # Antenna alignment (500ms)
│
└── gcs/                   # Ground Control Station (Student B)
    ├── mod.rs             # Exports all GCS modules
    ├── telemetry_rx.rs    # Receives, decodes, detects missing packets
    ├── command_sched.rs   # Schedules normal and urgent commands (≤2ms)
    ├── interlocks.rs      # Safety interlocks, blocks unsafe commands
    ├── monitor.rs         # Monitoring and backlog tracking
    └── logging.rs         # GCS event logger
```

---

## Key Real-Time Requirements

All of the following are **automatically measured and logged**:

### Satellite OCS

| Requirement | Threshold | Measured |
|-------------|-----------|----------|
| Thermal sensor jitter | < 1ms (1000 µs) | Per-execution |
| Scheduling drift | Expected vs actual start | Per-task |
| Latency (sensor→buffer) | Track per sample | Per-execution |
| Missed deadlines | Count + log | Per-task |
| Thermal miss streak | 3+ consecutive → safety alert | Tracked continuously |
| Buffer fill | Trigger degraded mode ≥ 80% | Monitored |
| Downlink init deadline | Within 5ms of window open | Per-window |
| Downlink prepare deadline | 30ms total window | Per-window |
| Fault recovery time | < 200ms else mission abort | Per-fault |
| CPU utilization | Active vs idle time | Continuous |

### GCS

| Requirement | Threshold | Measured |
|-------------|-----------|----------|
| Reception latency | From transmit to decode | Per-packet |
| Decode deadline | < 3ms    | Per-packet |
| Missing packets | 3+ consecutive → loss of contact | Tracked |
| Urgent command dispatch | ≤ 2ms    | Per-command |
| Interlock latency | Fault detect → command block | Per-command |
| Interlock latency critical | > 100ms → ground alert | Per-command |

---

## Core Algorithms

### Real-Time Scheduler (Rate Monotonic with Preemption)

The scheduler in  [scheduler.rs](satellite/scheduler.rs) implements:
- **Rate Monotonic (RM)**: Shorter period → higher priority
- **Early Deadline First (EDF)**: Closest deadline → higher priority
- **Thermal preemption**: Critical thermal task can preempt lower-priority tasks

```rust
// Pick next ready task based on strategy
let (task_idx, is_preempting, expected_start_us) = scheduler.next_task(now_us);
```

### Drift & Jitter Calculation

From [types.rs](common/types.rs):
- **Drift**: actual_start - expected_start (in microseconds)
- **Jitter**: variation in drift between consecutive cycles

For critical sensors:
- Jitter must be **< 1000 µs** (1ms)
- Violating this 3+ times in a row triggers a **safety alert**

### Degraded Mode

When buffer fill > 80%:
1. Set `degraded_mode = true`
2. Reduce low-priority sensor frequency
3. Drop low-priority data first
4. Skip non-critical tasks

---

## Fault Injection & Recovery

[faults.rs](satellite/faults.rs) automatically:
1. **Injects faults every 60 seconds** (one of: delayed sensor, corrupted data, delayed task, dropped packet)
2. **Tracks recovery time** from fault onset
3. **Mission abort** if recovery > 200ms

```rust
if fault_injector.should_inject(now_us) {
    let fault = fault_injector.inject(now_us);  // Picks a fault type
}
```

---

## Telemetry Pipeline

### Satellite OCS Downlink

1. **Task executes** → generates TelemetrySample with drift/jitter/latency
2. **Buffer**: Try to insert; if full, drop lowest-priority sample
3. **Visibility window opens** (simulated every 5s)
4. **Initialize**: Must be done within 5ms
5. **Prepare**: Compress & packetize within 30ms total window
6. **Transmit**: Send packets with queue latency tracking

### GCS Reception

1. **Receive packet** → measure arrival latency
2. **Decode** → must be done within 3ms
3. **Check sequence** → if gap, request resend
4. **Loss of contact** → after 3 consecutive missed packets
5. **Command dispatch** → can now send uplinks to satellite

---

## Logging Output

### Satellite Log: `satellite.log`

```
[0.050s] TASK_EXECUTION: ThermalSensor | drift=123 µs, latency=45 µs, deadline_miss=false
[0.100s] BUFFER: SAMPLE_DROPPED | fill=85.0%, dropped_total=3
[60.000s] FAULT_INJECTED: DelayedSensor
[60.150s] FAULT_RECOVERED: recovery_time=150000 µs
[5.000s] DOWNLINK: VISIBILITY_WINDOW_OPENED
[5.003s] DOWNLINK: PACKET_PREPARED: 12 samples, 240 bytes
[5.025s] DOWNLINK: PACKET_TRANSMITTED: latency=25000 µs
```

### GCS Log: `gcs.log`

```
[5.100s] TELEMETRY_RX: latency=100 µs, drift=50 µs
[5.101s] DECODE: latency=2500 µs, deadline_miss=false
[10.050s] COMMAND: id=1, type=Normal, accepted=true
[10.075s] COMMAND: id=2, type=Urgent, accepted=true
[15.100s] INTERLOCK: latency=45 µs, blocked=false
```

---

## Metrics Report

At simulation end, both satellite and GCS generate comprehensive reports showing:

### Satellite Report
- Per-task: executions, missed deadlines, drift/jitter/latency (avg/max/min)
- Buffer: samples dropped, current/peak fill, degraded mode triggers
- CPU: active/idle time, utilization %
- Downlink: packets created/transmitted/failed, TX queue latency
- Faults: injected count, recovery time, mission abort
- Safety: alerts raised, thermal miss streak, critical alert status
- Visibility: windows detected, init/prepare deadline misses

### GCS Report
- Telemetry: packets received/lost/corrupted, reception latency/drift, loss of contact events
- Decoding: deadline misses (>3ms), decode latency
- Resends: request count, failure count
- Commands: scheduled/accepted/rejected, urgent dispatch metrics
- Interlocks: triggered count, commands blocked, latency/critical alerts

---

## Running the Simulation

```bash
cargo build --release
cargo run --release
```

**Simulation Duration**: 30 seconds (configurable in `main.rs`)

**Output Files**:
- `satellite.log` - Satellite OCS events with timestamps
- `gcs.log` - GCS events with timestamps

**Console Output**: Final metrics reports for both systems

---

## Configuration

### Task Periods

Edit [types.rs](common/types.rs) to change task periods and deadlines:

```rust
pub fn thermal() -> Self {
    Self {
        period_ms: 50,        // Every 50ms
        deadline_ms: 50,      // Must complete in 50ms
        priority: 3,          // Highest priority
        is_critical: true,    // Can preempt others
        worst_case_exec_us: 5000,
    }
}
```

### Scheduling Strategy

In `main.rs`:

```rust
let scheduler = Arc::new(RealTimeScheduler::new(
    SchedulingStrategy::RateMonotonic,  // or EarliestDeadlineFirst
    tasks,
));
```

### Fault Injection Interval

In [faults.rs](satellite/faults.rs):

```rust
injection_interval_us: 60_000_000,  // 60 seconds (edit if needed)
```

### Visibility Window Timing

In `main.rs`:

```rust
const VISIBILITY_WINDOW_OPEN_US: u64 = 5_000_000;  // Every 5 seconds
```

---

## Extending the System

### Add a New Sensor Task

1. Create `satellite/tasks/my_sensor.rs`:
   ```rust
   pub struct MySensorTask { config: TaskConfig }
   impl MySensorTask {
       pub fn new() -> Self { Self { config: TaskConfig { ... } } }
       pub fn execute(&self) -> f32 { /* measurement */ }
   }
   ```

2. Add to task list in `main.rs`:
   ```rust
   let tasks = vec![
       TaskConfig::thermal(),
       // ... add your config here
   ];
   ```

3. Add case in scheduler loop:
   ```rust
   TaskType::MySensor => execute_my_sensor_task(&time_keeper, expected_start_us),
   ```

### Add a New GCS Safety Rule

Edit [interlocks.rs](gcs/interlocks.rs):
```rust
pub fn validate_command(&self, cmd: &CommandType, _now_us: u64) -> Result<(), String> {
    // Add new safety checks here
    if some_condition {
        return Err("reason for rejection".to_string());
    }
    Ok(())
}
```

---

## Dependencies

- `tokio` - Async runtime (for future expansion)
- `parking_lot` - Fast synchronization primitives
- `serde` - Serialization (used in types)
- `chrono` - Date/time utilities
- `crossbeam-channel` - Multi-producer channels
- `rand` - Random number generation (fault injection, sensor noise)

---

## Performance Notes

- **Microsecond precision timing**: Uses `Instant::now()` internally
- **Lock-free metrics**: Uses `RwLock` for thread-safe read-heavy metrics
- **Bounded resources**: Fixed-size buffers to prevent unbounded growth
- **Deterministic**: Seeded random (can be made fully deterministic if needed)

---

## Future Enhancements

- [ ] Full async/tokio-based design (currently using threads for simplicity)
- [ ] Network packet simulation (actual UDP/TCP)
- [ ] Hardware-in-the-loop interface
- [ ] Visualization dashboard
- [ ] Python analysis tools for metrics
- [ ] Configurable YAML mission files
- [ ] Multi-satellite swarm simulation

---

## Authors

**Satellite OCS (Student A)**: Real-time scheduling, sensor tasks, downlink, fault injection  
**GCS (Student B)**: Telemetry reception, command scheduling, safety interlocks

---

## License

Educational project - feel free to modify and extend!

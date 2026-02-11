mod common;
mod satellite;
mod gcs;

use common::*;
use satellite::*;
use gcs::*;
use std::sync::Arc;
use std::time::Duration;
use std::thread;

const SIMULATION_DURATION_S: u64 = 30; // Run for 30 seconds
const VISIBILITY_WINDOW_OPEN_US: u64 = 5_000_000; // Every 5 seconds

fn main() {
    println!("\n╔══════════════════════════════════════════════════════════════════╗");
    println!("║     DISTRIBUTED REAL-TIME SATELLITE OCS/GCS SYSTEM SIMULATOR    ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    // Initialize time keeper
    let time_keeper = TimeKeeper::new();
    let tk_clone = time_keeper.clone();

    // Initialize metrics collector
    let metrics = MetricsCollector::new();
    let metrics_clone_sat = Arc::clone(&metrics.satellite());
    let metrics_clone_gcs = Arc::clone(&metrics.gcs());

    // Initialize loggers
    let sat_logger = Arc::new(
        SatelliteLogger::new("satellite.log")
            .expect("Failed to create satellite logger"),
    );
    let gcs_logger = Arc::new(
        GcsEventLogger::new("gcs.log")
            .expect("Failed to create GCS logger"),
    );

    // Initialize satellite components
    let tasks = vec![
        TaskConfig::thermal(),
        TaskConfig::radiation(),
        TaskConfig::payload(),
        TaskConfig::compression(),
        TaskConfig::health_monitoring(),
        TaskConfig::antenna_alignment(),
    ];

    let scheduler = Arc::new(RealTimeScheduler::new(
        SchedulingStrategy::RateMonotonic,
        tasks,
    ));
    
    let telemetry_buffer = Arc::new(TelemetryBuffer::new(200));
    let downlink_manager = Arc::new(DownlinkManager::new());
    let fault_injector = Arc::new(FaultInjector::new());

    // Initialize GCS components
    let telemetry_rx = Arc::new(TelemetryReceiver::new());
    let command_scheduler = Arc::new(CommandScheduler::new());
    let safety_interlocks = Arc::new(SafetyInterlocks::new());
    let _gcs_monitor = Arc::new(GcsMonitor::new());
    let _resend_manager = Arc::new(ResendManager::new());

    // Clone for threads
    let tk = time_keeper.clone();
    let sat_logger_thread = Arc::clone(&sat_logger);
    let gcs_logger_thread = Arc::clone(&gcs_logger);
    let scheduler_thread = Arc::clone(&scheduler);
    let buffer_thread = Arc::clone(&telemetry_buffer);
    let downlink_thread = Arc::clone(&downlink_manager);
    let fault_thread = Arc::clone(&fault_injector);
    let telemetry_rx_thread = Arc::clone(&telemetry_rx);
    let cmd_sched_thread = Arc::clone(&command_scheduler);
    let interlocks_thread = Arc::clone(&safety_interlocks);
    let metrics_sat_thread = Arc::clone(&metrics_clone_sat);
    let metrics_gcs_thread = Arc::clone(&metrics_clone_gcs);

    // Spawn main real-time scheduling loop (satellite)
    let satellite_handle = thread::spawn(move || {
        run_satellite_engine(
            tk,
            scheduler_thread,
            buffer_thread,
            downlink_thread,
            fault_thread,
            sat_logger_thread,
            metrics_sat_thread,
        );
    });

    // Spawn GCS loop
    let gcs_handle = thread::spawn(move || {
        run_gcs_engine(
            tk_clone,
            telemetry_rx_thread,
            cmd_sched_thread,
            interlocks_thread,
            gcs_logger_thread,
            metrics_gcs_thread,
        );
    });

    // Wait for simulation to complete
    let sim_duration = Duration::from_secs(SIMULATION_DURATION_S);
    thread::sleep(sim_duration);

    println!("\n[SIMULATION] Waiting for threads to finish...");
    let _ = satellite_handle.join();
    let _ = gcs_handle.join();

    // Print final reports
    println!("\n{}", metrics.report_satellite());
    println!("{}", metrics.report_gcs());

    println!("\n✓ Logs written to satellite.log and gcs.log");
    println!("✓ Simulation complete!\n");
}

/// Run the satellite real-time scheduler and task execution engine
fn run_satellite_engine(
    time_keeper: TimeKeeper,
    scheduler: Arc<RealTimeScheduler>,
    buffer: Arc<TelemetryBuffer>,
    downlink: Arc<DownlinkManager>,
    fault_injector: Arc<FaultInjector>,
    logger: Arc<SatelliteLogger>,
    metrics: Arc<parking_lot::RwLock<SatelliteMetrics>>,
) {
    let mut last_visibility_check_us = 0;
    let mut last_drift_sample: Option<u64> = None;
    let mut thermal_miss_streak = 0;
    let mut samples_dropped = 0;
    let mut active_time_us = 0;

    logger.log_message("═══════════════════════════════════════════════════════════════");
    logger.log_message("SATELLITE OCS - REAL-TIME SCHEDULING ENGINE STARTED");
    logger.log_message("Strategy: Rate Monotonic (RM) with Thermal Preemption");
    logger.log_message("═══════════════════════════════════════════════════════════════\n");

    loop {
        let now_us = time_keeper.elapsed_us();

        // Update metrics timestamp
        {
            let mut m = metrics.write();
            m.simulation_time_us = now_us;
        }

        // Check for fault injection (every 60 seconds)
        if fault_injector.should_inject(now_us) {
            let fault_type = fault_injector.inject(now_us);
            logger.log_fault(&fault_type, now_us);

            {
                let mut m = metrics.write();
                m.faults_injected += 1;
            }
        }

        // Attempt recovery
        if fault_injector.is_fault_active() {
            // Simulate recovery condition (30% chance per cycle)
            if rand::random::<f32>() < 0.3 {
                if fault_injector.attempt_recovery(now_us) {
                    if let Some(recovery_time_us) = fault_injector.last_recovery_time_us() {
                        let exceeds = recovery_time_us > 200_000; // 200ms threshold
                        logger.log_recovery(now_us, recovery_time_us, exceeds);

                        let mut m = metrics.write();
                        m.faults_recovered += 1;

                        if exceeds {
                            logger.log_safety_alert("MISSION_ABORT_TRIGGERED: Recovery time exceeded 200ms", now_us);
                            m.mission_abort_triggered = true;
                        }
                    }
                }
            }
        }

        // Scheduler: get next task to run
        let next_task = scheduler.next_task(now_us);
        if let Some((task_idx, is_preempting, expected_start_us)) = next_task {
            if is_preempting {
                logger.log_message(&format!(
                    "[{:.3}s] PREEMPTION: Thermal task preempts lower priority",
                    now_us as f64 / 1_000_000.0
                ));
            }

            // Execute the task
            let task = scheduler.get_task(task_idx).unwrap();
            let sample = match task.task_type {
                TaskType::ThermalSensor => execute_thermal_task(&time_keeper, expected_start_us),
                TaskType::RadiationSensor => execute_radiation_task(&time_keeper, expected_start_us),
                TaskType::PayloadSensor => execute_payload_task(&time_keeper, expected_start_us),
                _ => {
                    // Other tasks don't produce telemetry
                    scheduler.task_completed(task_idx, now_us);
                    continue;
                }
            };

            // Check deadline
            let missed_deadline = sample.drift_us > (task.deadline_ms * 1000) as u64;

            // Jitter calculation
            let jitter = if let Some(last_drift) = last_drift_sample {
                if sample.drift_us >= last_drift {
                    sample.drift_us - last_drift
                } else {
                    last_drift - sample.drift_us
                }
            } else {
                0
            };
            last_drift_sample = Some(sample.drift_us);

            // Check critical signal constraint: jitter < 1ms for thermal
            if task.is_critical && jitter > 1000 {
                logger.log_safety_alert(&format!(
                    "THERMAL_JITTER_VIOLATION: {} µs > 1ms threshold",
                    jitter
                ), now_us);
                thermal_miss_streak += 1;
            } else {
                thermal_miss_streak = 0;
            }

            // Check for 3+ consecutive thermal misses
            if thermal_miss_streak >= 3 {
                logger.log_safety_alert("THERMAL_CRITICAL: 3+ consecutive deadline/jitter violations", now_us);
                {
                    let mut m = metrics.write();
                    m.thermal_critical_alert_triggered = true;
                    m.safety_alerts += 1;
                    m.thermal_miss_streak = thermal_miss_streak;
                }
                thermal_miss_streak = 0; // Reset
            }

            // Try to insert into buffer
            match buffer.try_insert(sample.clone()) {
                Ok(_) => {
                    logger.log_task_execution(
                        &task.task_type.to_string(),
                        &sample,
                        missed_deadline,
                    );
                }
                Err(_) => {
                    samples_dropped += 1;
                    logger.log_buffer_event(
                        "SAMPLE_DROPPED",
                        now_us,
                        buffer.fill_level(),
                        samples_dropped,
                    );
                }
            }

            // Update metrics
            {
                let mut m = metrics.write();
                m.task_metrics
                    .entry(task.task_type.to_string())
                    .or_insert_with(|| {
                        TaskMetrics {
                            task_name: task.task_type.to_string(),
                            ..Default::default()
                        }
                    })
                    .total_executions += 1;

                if missed_deadline {
                    m.task_metrics.get_mut(&task.task_type.to_string()).unwrap().missed_deadlines += 1;
                }

                m.buffer_samples_dropped = samples_dropped;
                m.buffer_current_fill = buffer.fill_level();
                if buffer.fill_level() > m.buffer_max_fill {
                    m.buffer_max_fill = buffer.fill_level();
                }
            }

            // Trigger degraded mode if buffer > 80%
            let fill = buffer.fill_level();
            if fill > 0.8 {
                logger.log_degraded_mode(now_us, true);
                let mut m = metrics.write();
                m.degraded_mode_active = true;
                m.degraded_mode_triggers += 1;
            } else {
                let mut m = metrics.write();
                m.degraded_mode_active = false;
            }

            // Mark task as completed
            scheduler.task_completed(task_idx, now_us);
        }

        // Simulate visibility window opening
        if now_us >= last_visibility_check_us + VISIBILITY_WINDOW_OPEN_US {
            downlink.visibility_window.open(now_us);
            logger.log_downlink_event("VISIBILITY_WINDOW_OPENED", now_us);

            {
                let mut m = metrics.write();
                m.visibility_windows_detected += 1;
            }

            // Try to initialize downlink (must be within 5ms)
            if !downlink.initialize(now_us) {
                logger.log_downlink_event("INIT_DEADLINE_MISSED", now_us);
                {
                    let mut m = metrics.write();
                    m.visibility_init_deadline_misses += 1;
                }
            } else {
                // Compress and packetize samples
                let samples = buffer.drain_all();
                if !samples.is_empty() {
                    let compressed_size = samples.len() * 10; // rough estimate
                    let packet = DataPacket {
                        packet_id: {
                            let m = metrics.read();
                            m.packets_created + 1
                        },
                        samples,
                        compressed_size_bytes: compressed_size,
                        created_us: now_us,
                        enqueued_for_transmission_us: now_us,
                        transmission_deadline_us: now_us + 30_000,
                    };

                    if downlink.tx_queue.enqueue(packet.clone()).is_ok() {
                        logger.log_downlink_event(
                            &format!("PACKET_PREPARED: {} samples, {} bytes", 
                                packet.samples.len(), 
                                packet.compressed_size_bytes),
                            now_us,
                        );

                        {
                            let mut m = metrics.write();
                            m.packets_created += 1;
                        }
                    }
                }
            }

            // Try to transmit
            while let Some(packet) = downlink.transmit_next(now_us) {
                let latency = now_us - packet.created_us;
                logger.log_downlink_event(
                    &format!("PACKET_TRANSMITTED: latency={} µs", latency),
                    now_us,
                );

                {
                    let mut m = metrics.write();
                    m.packets_transmitted += 1;
                    m.avg_tx_queue_latency_us = 
                        (m.avg_tx_queue_latency_us + latency) / 2;
                    m.max_tx_queue_latency_us = m.max_tx_queue_latency_us.max(latency);
                }
            }

            downlink.visibility_window.close();
            last_visibility_check_us = now_us;
        }

        // CPU utilization tracking
        active_time_us += 100; // Approximate active time per iteration
        let total_us = now_us;
        if total_us > 0 {
            let idle_us = total_us.saturating_sub(active_time_us);
            {
                let mut m = metrics.write();
                m.total_active_us = active_time_us;
                m.total_idle_us = idle_us;
                m.cpu_utilization_percent = 
                    ((active_time_us as f64 / total_us as f64) * 100.0) as f32;
            }
        }

        // Check exit condition
        if now_us >= 30_000_000 {
            break;
        }

        // Yield to other threads
        thread::sleep(Duration::from_micros(10));
    }

    logger.log_message("\nSATELLITE ENGINE SHUTDOWN");
}

/// Run the GCS telemetry reception and command scheduling engine
fn run_gcs_engine(
    time_keeper: TimeKeeper,
    telemetry_rx: Arc<TelemetryReceiver>,
    cmd_sched: Arc<CommandScheduler>,
    interlocks: Arc<SafetyInterlocks>,
    logger: Arc<GcsEventLogger>,
    metrics: Arc<parking_lot::RwLock<GcsMetrics>>,
) {
    let mut command_cycle = 0;

    logger.log_message("═══════════════════════════════════════════════════════════════");
    logger.log_message("GCS - TELEMETRY RECEPTION AND COMMAND UPLINK ENGINE STARTED");
    logger.log_message("═══════════════════════════════════════════════════════════════\n");

    loop {
        let now_us = time_keeper.elapsed_us();

        // Update metrics
        {
            let mut m = metrics.write();
            m.simulation_time_us = now_us;
        }

        // Simulate command scheduling
        command_cycle += 1;

        // Schedule commands periodically
        if command_cycle % 10 == 0 {
            // Schedule normal command
            let cmd_id = cmd_sched.schedule_command(CommandType::NormalPriority, now_us);
            {
                let mut m = metrics.write();
                m.commands_scheduled += 1;
            }

            // Validate and dispatch
            if interlocks.validate_command(&CommandType::NormalPriority, now_us).is_ok() {
                logger.log_command(now_us, cmd_id, "Normal", true, None);
                {
                    let mut m = metrics.write();
                    m.commands_accepted += 1;
                }
            } else {
                logger.log_command(now_us, cmd_id, "Normal", false, Some("Failed validation"));
                {
                    let mut m = metrics.write();
                    m.commands_rejected += 1;
                }
            }
        }

        // Schedule urgent commands periodically
        if command_cycle % 30 == 0 {
            let _cmd_id = cmd_sched.schedule_command(CommandType::UrgentDispatch, now_us);
            
            // Measure interlock latency
            let interlock_start = now_us;
            if interlocks.validate_command(&CommandType::UrgentDispatch, now_us).is_ok() {
                let interlock_latency = now_us - interlock_start;
                
                if interlock_latency > 100_000 {
                    // > 100ms threshold
                    logger.log_critical_alert(now_us, &format!(
                        "Interlock latency exceeded 100ms: {} µs",
                        interlock_latency
                    ));
                    {
                        let mut m = metrics.write();
                        m.critical_ground_alerts += 1;
                    }
                }

                // Dispatch with 2ms urgency
                if let Some((_, delay)) = cmd_sched.dispatch_next(now_us, interlocks.is_satellite_healthy()) {
                    if delay > 2000 {
                        logger.log_message(&format!(
                            "[{:.3}s] URGENT_DISPATCH_LATE: {} µs > 2ms",
                            now_us as f64 / 1_000_000.0,
                            delay
                        ));
                        {
                            let mut m = metrics.write();
                            m.urgent_commands_late += 1;
                        }
                    } else {
                        {
                            let mut m = metrics.write();
                            m.urgent_commands_on_time += 1;
                        }
                    }
                }

                {
                    let mut m = metrics.write();
                    m.commands_accepted += 1;
                }
            } else {
                {{
                    let mut m = metrics.write();
                    m.commands_rejected += 1;
                }}
            }

            {
                let mut m = metrics.write();
                m.commands_scheduled += 1;
            }
        }

        // Simulate loss of contact detection
        if telemetry_rx.is_loss_of_contact() {
            logger.log_loss_of_contact(now_us);
            {
                let mut m = metrics.write();
                m.loss_of_contact_events += 1;
            }
        }

        // Check simulation end
        if now_us >= 30_000_000 {
            break;
        }

        thread::sleep(Duration::from_millis(10));
    }

    logger.log_message("\nGCS ENGINE SHUTDOWN");
}
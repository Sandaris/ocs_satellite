pub mod thermal;
pub mod radiation;
pub mod payload;
pub mod compression;
pub mod health;
pub mod antenna;

use crate::common::*;

/// Simulate sensor read and return a telemetry sample
pub fn execute_thermal_task(
    time_keeper: &TimeKeeper,
    expected_start_us: u64,
) -> TelemetrySample {
    let now_us = time_keeper.elapsed_us();
    
    // Simulate sensor reading (1-2ms)
    std::thread::sleep(std::time::Duration::from_micros(1500));
    let sensor_read_finish_us = time_keeper.elapsed_us();

    // Simulate buffer insertion (100-200us)
    std::thread::sleep(std::time::Duration::from_micros(150));
    let buffer_insert_finish_us = time_keeper.elapsed_us();

    TelemetrySample {
        task_type: TaskType::ThermalSensor,
        sensor_id: 1,
        value: 45.2 + (rand::random::<f32>() * 5.0),
        timestamp_ms: time_keeper.elapsed_ms() as u128,
        expected_start_us,
        actual_start_us: now_us,
        sensor_read_time_us: sensor_read_finish_us - now_us,
        buffer_insert_time_us: buffer_insert_finish_us - sensor_read_finish_us,
        actual_finish_us: buffer_insert_finish_us,
        drift_us: if now_us >= expected_start_us { now_us - expected_start_us } else { expected_start_us - now_us },
        latency_us: buffer_insert_finish_us - sensor_read_finish_us,
    }
}

pub fn execute_radiation_task(
    time_keeper: &TimeKeeper,
    expected_start_us: u64,
) -> TelemetrySample {
    let now_us = time_keeper.elapsed_us();
    
    std::thread::sleep(std::time::Duration::from_micros(1200));
    let sensor_read_finish_us = time_keeper.elapsed_us();

    std::thread::sleep(std::time::Duration::from_micros(140));
    let buffer_insert_finish_us = time_keeper.elapsed_us();

    TelemetrySample {
        task_type: TaskType::RadiationSensor,
        sensor_id: 2,
        value: 0.85 + (rand::random::<f32>() * 0.3),
        timestamp_ms: time_keeper.elapsed_ms() as u128,
        expected_start_us,
        actual_start_us: now_us,
        sensor_read_time_us: sensor_read_finish_us - now_us,
        buffer_insert_time_us: buffer_insert_finish_us - sensor_read_finish_us,
        actual_finish_us: buffer_insert_finish_us,
        drift_us: if now_us >= expected_start_us { now_us - expected_start_us } else { expected_start_us - now_us },
        latency_us: buffer_insert_finish_us - sensor_read_finish_us,
    }
}

pub fn execute_payload_task(
    time_keeper: &TimeKeeper,
    expected_start_us: u64,
) -> TelemetrySample {
    let now_us = time_keeper.elapsed_us();
    
    std::thread::sleep(std::time::Duration::from_micros(2000));
    let sensor_read_finish_us = time_keeper.elapsed_us();

    std::thread::sleep(std::time::Duration::from_micros(180));
    let buffer_insert_finish_us = time_keeper.elapsed_us();

    TelemetrySample {
        task_type: TaskType::PayloadSensor,
        sensor_id: 3,
        value: 1024.5 + (rand::random::<f32>() * 100.0),
        timestamp_ms: time_keeper.elapsed_ms() as u128,
        expected_start_us,
        actual_start_us: now_us,
        sensor_read_time_us: sensor_read_finish_us - now_us,
        buffer_insert_time_us: buffer_insert_finish_us - sensor_read_finish_us,
        actual_finish_us: buffer_insert_finish_us,
        drift_us: if now_us >= expected_start_us { now_us - expected_start_us } else { expected_start_us - now_us },
        latency_us: buffer_insert_finish_us - sensor_read_finish_us,
    }
}

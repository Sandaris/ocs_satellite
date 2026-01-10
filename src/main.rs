// main.rs

// 1. Declare the other files as modules
mod satellite_onboard_control_system;
mod ground_control_station;

use eframe::egui;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use crossbeam_channel::{bounded, Receiver};
use parking_lot::Mutex;
use std::fs::File;
use std::io::Write;
// Import the updated structs from your satellite module
use satellite_onboard_control_system::{TelemetryPacket, SystemMetrics, run_satellite_engine, SatelliteStatus};

struct OcsGui {
    rx: Receiver<TelemetryPacket>,
    metrics: Arc<Mutex<SystemMetrics>>,
    fault_active: Arc<AtomicBool>,
    history: Vec<f32>,
}

impl OcsGui {
    fn new(rx: Receiver<TelemetryPacket>, metrics: Arc<Mutex<SystemMetrics>>, fault: Arc<AtomicBool>) -> Self {
        Self { rx, metrics, fault_active: fault, history: Vec::new() }
    }

    fn export_to_txt(&self) -> std::io::Result<()> {
        let m = self.metrics.lock();
        let mut file = File::create("simulation_report.txt")?;
        
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");

        writeln!(file, "==========================================")?;
        writeln!(file, "   CUBESAT OCS MISSION REPORT")?;
        writeln!(file, "   Generated: {}", timestamp)?;
        writeln!(file, "==========================================\n")?;
        
        writeln!(file, "[TIMING PERFORMANCE]")?;
        writeln!(file, "Last Scheduling Drift: {} us", m.current_drift_us)?;
        writeln!(file, "Last Real-Time Jitter: {} us", m.current_jitter_us)?;
        writeln!(file, "Total Missed Deadlines: {}", m.missed_deadlines)?;
        
        writeln!(file, "\n[SYSTEM LOAD]")?;
        writeln!(file, "CPU Utilization: {:.2}%", m.cpu_utilization)?;
        writeln!(file, "Buffer Fill Rate: {:.1}%", m.buffer_fill * 100.0)?;
        writeln!(file, "Degraded Mode: {}", if m.is_degraded { "ACTIVE" } else { "INACTIVE" })?;
        
        writeln!(file, "\n[FAULT MANAGEMENT]")?;
        writeln!(file, "Last Recovery Time: {} ms", m.recovery_time_ms)?;
        writeln!(file, "Fault Status: {}", if self.fault_active.load(Ordering::SeqCst) { "CRITICAL FAULT" } else { "NOMINAL" })?;
        
        writeln!(file, "\n==========================================")?;
        writeln!(file, "REPORT END")?;
        
        Ok(())
    }
}

impl eframe::App for OcsGui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Drain receiver to keep UI updated
        while let Ok(packet) = self.rx.try_recv() {
            self.history.push(packet.value);
            if self.history.len() > 50 { self.history.remove(0); }
        }

        let m = self.metrics.lock();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🛰️ CubeSat OCS Terminal (Windows)");
            ui.separator();

            // METRICS GRID - Updated with REAL drift and jitter
            egui::Grid::new("metrics_grid").spacing([40.0, 10.0]).show(ui, |ui| {
                ui.label("Scheduling Drift:");
                ui.label(format!("{} µs", m.current_drift_us));
                ui.end_row();

                ui.label("Real-Time Jitter:");
                ui.label(format!("{} µs", m.current_jitter_us));
                ui.end_row();

                ui.label("Missed Deadlines:");
                ui.colored_label(egui::Color32::RED, m.missed_deadlines.to_string());
                ui.end_row();

                ui.label("CPU Utilization:");
                ui.label(format!("{:.2}%", m.cpu_utilization));
                ui.end_row();

                ui.label("Last Recovery:");
                ui.colored_label(egui::Color32::LIGHT_BLUE, format!("{} ms", m.recovery_time_ms));
                ui.end_row();
            });

            ui.add_space(20.0);

            // BUFFER & DEGRADED MODE
            ui.label(format!("Downlink Buffer Fill: {:.1}%", m.buffer_fill * 100.0));
            ui.add(egui::ProgressBar::new(m.buffer_fill));
            
            if m.is_degraded {
                ui.colored_label(egui::Color32::from_rgb(255, 165, 0), "⚠️ DEGRADED MODE ACTIVE");
            }

            ui.add_space(20.0);

            // FAULT INJECTION SECTION
            ui.horizontal(|ui| {
                if ui.add_sized([120.0, 40.0], egui::Button::new("🔥 Inject Fault")).clicked() {
                    self.fault_active.store(true, Ordering::SeqCst);
                }

                if self.fault_active.load(Ordering::SeqCst) {
                    if ui.add_sized([120.0, 40.0], egui::Button::new("🔧 Manual Recovery")).clicked() {
                        self.fault_active.store(false, Ordering::SeqCst);
                    }
                }
            });

            // GCS MODULE TEST (Irfan Folder Test)
            ui.add_space(20.0);
            ui.separator();
            ui.label("Ground Control Status (Terminal Output):");
            let status = SatelliteStatus {
                battery_level: 85,
                altitude_km: 550.0,
                drift_us: m.current_drift_us,
            };
            ground_control_station::monitor_satellite(&status);

            ui.add_space(20.0);
            ui.separator();

            if ui.add_sized([ui.available_width(), 40.0], egui::Button::new("💾 Export Mission Report (.txt)")).clicked() {
                match self.export_to_txt() {
                    Ok(_) => println!("Successfully saved simulation_report.txt"),
                    Err(e) => println!("Failed to save report: {}", e),
                }
            }
        });

        

        ctx.request_repaint(); 

        
    }
}

fn main() -> eframe::Result<()> {
    let (tx, rx) = bounded(100);
    
    // Initialize with the new fields added to SystemMetrics
    let metrics = Arc::new(Mutex::new(SystemMetrics {
        missed_deadlines: 0,
        cpu_utilization: 0.0,
        buffer_fill: 0.0,
        is_degraded: false,
        current_drift_us: 0,
        current_jitter_us: 0,
        recovery_time_ms: 0,
    }));
    
    let fault = Arc::new(AtomicBool::new(false));

    // Spawn the Background Satellite Engine
    let m_clone = Arc::clone(&metrics);
    let f_clone = Arc::clone(&fault);
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(run_satellite_engine(tx, m_clone, f_clone));
    });

    let options = eframe::NativeOptions::default();
    
    eframe::run_native(
        "OCS Simulation - Part A",
        options,
        Box::new(|_cc| {
            Box::new(OcsGui::new(rx, metrics, fault))
        }),
    )
}
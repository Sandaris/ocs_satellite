// ground_control_station.rs

// This allows us to use the SatelliteStatus struct defined in your other file
use crate::satellite_onboard_control_system::SatelliteStatus;

pub fn monitor_satellite(data: &SatelliteStatus) {
    println!("\n--- [GCS] Monitoring Dashboard ---");
    println!("Status Received: Battery at {}%", data.battery_level);
    println!("Current Orbital Altitude: {}km", data.altitude_km);

    println!("\nTesting Irfan Folder, all good\n");

    if data.battery_level < 20 {
        println!("ALERT: Low battery! Initiating power-saving mode.");
    } else {
        println!("Signal Strength: Strong. All systems nominal.");
    }
    println!("-----------------------------------\n");
    
}
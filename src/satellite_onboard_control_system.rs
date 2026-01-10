// satellite_onboard_control_system.rs

pub struct SatelliteStatus {
    pub battery_level: u8,
    pub altitude_km: u32,
    pub system_active: bool,
}

/// The core function to initialize and check the satellite systems
pub fn run_ocs_diagnostics() -> SatelliteStatus {
    println!("--- Satellite OCS: Starting System Check ---");

    println!("\nTesting KW Folder, all good\n");
    
    // Simulate some logic
    let status = SatelliteStatus {
        battery_level: 95,
        altitude_km: 550,
        system_active: true,
    };

    if status.system_active {
        println!("OCS Status: Systems Nominal at {}km.", status.altitude_km);
    } else {
        println!("OCS Warning: System Malfunction detected!");
    }

    status
}
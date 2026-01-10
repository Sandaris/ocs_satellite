// main.rs

// 1. Declare the other files as modules
mod satellite_onboard_control_system;
mod ground_control_station;

fn main() {
    println!("Initializing Mission Control...");

    // 2. Call the core function from the OCS file
    // We access it using the filename followed by ::
    let satellite_info = satellite_onboard_control_system::run_ocs_diagnostics();

    println!("Main Execution: Received battery telemetry: {}%", satellite_info.battery_level);
    
    // You can now add logic here to pass this data 
    // to your team member's ground_control_station.rs later

    // 3. RUN GCS (Teammate's Code): Send that data to the ground station to test
    ground_control_station::monitor_satellite(&satellite_info);
}
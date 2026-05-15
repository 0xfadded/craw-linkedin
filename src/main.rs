use rpassword::read_password;
use std::io::{self, Write};
use api::LinkedInClient;
use excel::write_contacts_to_excel;
use serde_json::Value;

pub mod api;
pub mod excel;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== LinkedIn Connections Scraper ===");

    print!("Enter your li_at cookie: ");
    io::stdout().flush()?;
    let li_at = read_password()?;

    print!("Enter your JSESSIONID cookie (include quotes if any): ");
    io::stdout().flush()?;
    let jsessionid = read_password()?;

    let jsessionid = jsessionid.trim_matches('"').to_string();

    if li_at.is_empty() || jsessionid.is_empty() {
        println!("Error: Both li_at and JSESSIONID are required.");
        return Ok(());
    }

    println!("Initializing client...");
    let client = match LinkedInClient::new(&li_at, &jsessionid) {
        Ok(c) => c,
        Err(e) => {
            println!("Failed to create client: {}", e);
            return Ok(());
        }
    };

    println!("Fetching connections...");
    let connections = match client.fetch_connections() {
        Ok(conns) => conns,
        Err(e) => {
            println!("Failed to fetch connections: {}", e);
            return Ok(());
        }
    };

    println!("Found {} connections.", connections.len());

    let mut all_data: Vec<(Value, Value)> = Vec::new();

    for (i, conn) in connections.iter().enumerate() {
        let mut profile_id_opt = None;
        if let Some(mini_profile) = conn.get("miniProfile") {
            if let Some(public_id) = mini_profile.get("publicIdentifier") {
                profile_id_opt = public_id.as_str().map(|s| s.to_string());
            } else if let Some(entity_urn) = mini_profile.get("entityUrn") {
                if let Some(urn_str) = entity_urn.as_str() {
                    let parts: Vec<&str> = urn_str.split(':').collect();
                    if parts.len() > 3 {
                        profile_id_opt = Some(parts[3].to_string());
                    }
                }
            }
        }

        if let Some(profile_id) = profile_id_opt {
            print!("\rFetching contact info {}/{} ...", i + 1, connections.len());
            io::stdout().flush()?;

            match client.fetch_contact_info(&profile_id) {
                Ok(info) => {
                    all_data.push((conn.clone(), info));
                }
                Err(e) => {
                    println!("\nFailed to fetch contact info for {}: {}", profile_id, e);
                }
            }

            // Be nice to the API
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    }

    println!("\nFetched contact info for {} connections.", all_data.len());

    let filename = "linkedin_contacts.xlsx";
    println!("Exporting to {}...", filename);
    if let Err(e) = write_contacts_to_excel(&all_data, filename) {
        println!("Failed to write to excel: {}", e);
    } else {
        println!("Successfully exported data to {}", filename);
    }

    Ok(())
}

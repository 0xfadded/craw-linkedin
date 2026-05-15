use rust_xlsxwriter::Workbook;
use serde_json::Value;
use std::error::Error;

pub fn write_contacts_to_excel(
    contacts: &[(Value, Value)],
    filename: &str,
) -> Result<(), Box<dyn Error>> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();

    worksheet.write_string(0, 0, "First Name")?;
    worksheet.write_string(0, 1, "Last Name")?;
    worksheet.write_string(0, 2, "Email")?;
    worksheet.write_string(0, 3, "Phone Numbers")?;
    worksheet.write_string(0, 4, "LinkedIn URL")?;

    for (row, (conn, info)) in contacts.iter().enumerate() {
        let row_idx = (row + 1) as u32;

        let mut first_name = "";
        let mut last_name = "";

        if let Some(mini_profile) = conn.get("miniProfile") {
            if let Some(fn_val) = mini_profile.get("firstName") {
                first_name = fn_val.as_str().unwrap_or("");
            }
            if let Some(ln_val) = mini_profile.get("lastName") {
                last_name = ln_val.as_str().unwrap_or("");
            }
        }

        let email = info.get("emailAddress").and_then(|v| v.as_str()).unwrap_or("");

        let mut phone_numbers_str = String::new();
        if let Some(phones) = info.get("phoneNumbers").and_then(|v| v.as_array()) {
            let phone_list: Vec<&str> = phones
                .iter()
                .filter_map(|p| p.get("number").and_then(|n| n.as_str()))
                .collect();
            phone_numbers_str = phone_list.join(", ");
        }

        let mut profile_url = String::new();
        if let Some(mini_profile) = conn.get("miniProfile") {
            if let Some(public_id) = mini_profile.get("publicIdentifier") {
                if let Some(id) = public_id.as_str() {
                    profile_url = format!("https://www.linkedin.com/in/{}", id);
                }
            }
        }

        worksheet.write_string(row_idx, 0, first_name)?;
        worksheet.write_string(row_idx, 1, last_name)?;
        worksheet.write_string(row_idx, 2, email)?;
        worksheet.write_string(row_idx, 3, &phone_numbers_str)?;
        worksheet.write_string(row_idx, 4, &profile_url)?;
    }

    workbook.save(filename)?;

    Ok(())
}

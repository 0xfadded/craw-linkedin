use reqwest::blocking::Client;
use reqwest::header::{self, HeaderMap, HeaderValue};
use serde_json::Value;
use std::error::Error;

const API_BASE_URL: &str = "https://www.linkedin.com/voyager/api";

pub struct LinkedInClient {
    client: Client,
}

impl LinkedInClient {
    pub fn new(li_at: &str, jsessionid: &str) -> Result<Self, Box<dyn Error>> {
        let mut headers = HeaderMap::new();

        let cookie_str = format!("li_at={}; JSESSIONID=\"{}\"", li_at, jsessionid);
        headers.insert(header::COOKIE, HeaderValue::from_str(&cookie_str)?);
        headers.insert("csrf-token", HeaderValue::from_str(jsessionid)?);
        headers.insert("accept", HeaderValue::from_static("application/vnd.linkedin.normalized+json+2.1"));
        headers.insert(
            header::USER_AGENT,
            HeaderValue::from_static("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_13_5) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/66.0.3359.181 Safari/537.36")
        );

        let client = Client::builder()
            .default_headers(headers)
            .build()?;

        Ok(Self { client })
    }

    pub fn fetch_connections(&self) -> Result<Vec<Value>, Box<dyn Error>> {
        let mut all_connections = Vec::new();
        let mut start = 0;
        let count = 100;

        loop {
            let url = format!("{}/relationships/connections?count={}&start={}", API_BASE_URL, count, start);
            let res = self.client.get(&url).send()?;

            if !res.status().is_success() {
                println!("Failed to fetch connections. Status: {}", res.status());
                break;
            }

            let data: Value = res.json()?;

            let elements = data["elements"].as_array();
            if let Some(elements) = elements {
                if elements.is_empty() {
                    break;
                }
                for element in elements {
                    all_connections.push(element.clone());
                }
                start += count;
            } else {
                break;
            }
        }

        Ok(all_connections)
    }

    pub fn fetch_contact_info(&self, profile_id: &str) -> Result<Value, Box<dyn Error>> {
        let url = format!("{}/identity/profiles/{}/profileContactInfo", API_BASE_URL, profile_id);
        let res = self.client.get(&url).send()?;

        if !res.status().is_success() {
            return Err(format!("Failed to fetch contact info. Status: {}", res.status()).into());
        }

        let data: Value = res.json()?;
        Ok(data)
    }
}

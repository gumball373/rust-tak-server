use std::fmt::{Write};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct CoTGroup {
    pub name: String,
    pub role: String,
}

pub struct CoTEvent {
    pub uid: String,
    pub cot_type: String,
    pub how: String,
    pub time: String,
    pub start: String,
    pub stale: String,
    pub lat: f64,
    pub lon: f64,
    pub hae: f64,
    pub ce: f64,
    pub le: f64,
    pub spd: f64,
    pub brg: f64,
    pub battery_percentage: String,
    pub endpoint: String,
    pub callsign: String,
    pub group: CoTGroup,
    pub intent: String,
    pub os: String,
    pub device: String,
    pub version: String,
    pub platform: String
}

impl CoTEvent {
    pub fn to_xml(&self) -> String {
        let mut xml = String::new();

        // Start <event> tag
        write!(
            &mut xml,
            r#"<event version="2.0" uid="{}" type="{}" how="{}" time="{}" start="{}" stale="{}">"#,
            self.uid, self.cot_type, self.how, self.time, self.start, self.stale
        ).unwrap();

        // Add <point>
        write!(
            &mut xml,
            r#"<point lat="{}" lon="{}" hae="{}" ce="{}" le="{}"/>"#,
            self.lat, self.lon, self.hae, self.ce, self.le
        ).unwrap();

        // Add <detail> with <contact>
        write!(
            &mut xml,
            r#"<detail><contact endpoint="{}:udp" callsign="{}"/><__group name="{}" role="{}"></__group>"#,
            self.endpoint, self.callsign, self.group.name, self.group.role
        ).unwrap();

        write!(
            &mut xml,
            r#"<status battery="{}"></status>"#,
            self.battery_percentage
        ).unwrap();

        write!(
            &mut xml,
            r#"<remarks>{}</remarks>"#,
            self.intent
        ).unwrap();

        write!(
            &mut xml,
            r#"<track speed="{}" course="{}" />"#,
            self.spd, self.brg
        ).unwrap();

        write!(
            &mut xml,
            r#"<takv platform="{}" os="{}" device="{}" version="{}" />"#,
            self.platform, self.os, self.device, self.version
        ).unwrap();

        // Close </event>
        xml.push_str("</detail></event>");

        xml
    }
}
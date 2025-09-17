use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc};
use chrono::{Duration, Utc};
use std::{io, thread};
use std::mem::MaybeUninit;
use std::str::FromStr;
use socket2::{Domain, Protocol, Socket, Type};

use crate::cot::{CoTEvent, CoTGroup};

const MULTICAST_TAK_HOST: &str = "239.2.3.1";
const MULTICAST_TAK_PORT: &str = "6969";
const LOCAL_IP: &str = "127.0.0.1";

#[derive(Debug)]
pub struct TAKServer {
    pub socket: Arc<socket2::Socket>,
    pub socket_sender: Arc<socket2::Socket>,
    pub addr: Arc<socket2::SockAddr>,
}

impl TAKServer {
    pub fn new() -> Self  {
        let socket_listener: Socket = init_listener(&LOCAL_IP);
        let broadcast_ip_port = set_host_parameters(&MULTICAST_TAK_HOST, &MULTICAST_TAK_PORT);
        let addr: SocketAddr = broadcast_ip_port.parse().unwrap();
        let socket_sender: socket2::Socket = init_sender(&LOCAL_IP);

        println!("Sending multicast packets to {}", addr);
        
        Self {
            socket: Arc::new(socket_listener),
            socket_sender: Arc::new(socket_sender),
            addr: Arc::new(addr.into()),
        }
    }
    
    pub fn start_tak_server(&mut self) {
        let socket_arc = self.socket_sender.clone();
        let addr_arc = self.addr.clone();
        thread::spawn(move || {
            loop{
                let socket_clone = socket_arc.clone();
                let addr_clone = addr_arc.clone();
                broadcast_tak(socket_clone, addr_clone);
                thread::sleep(std::time::Duration::from_secs(1));
            }
        });
    }
    
    pub fn start_tak_listener(&self) {
        let socket_arc = self.socket.clone();
        thread::spawn(move || {
            loop {
                let mut buf: Vec<MaybeUninit<u8>> = Vec::with_capacity(2048);
                unsafe {
                    buf.set_len(2048);
                }
                let result: Vec<MaybeUninit<u8>>;
                match socket_arc.recv_from(&mut buf) {
                    Ok((number_of_bytes, _addr)) => {
                        result = Vec::from(&buf[..number_of_bytes]);
                        println!("received TAK bytes: {:?}", number_of_bytes);
                    }
                    Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                        continue;
                    }
                    Err(_) => todo!(),
                }
                let mut out_bytes: Vec<u8> = vec![];
                for (_i, x) in result.iter().enumerate() {
                    unsafe {
                        out_bytes.push(x.assume_init());
                    }
                }
                match String::from_utf8(out_bytes.clone()) {
                    Ok(_out_str) => {
                        // message parsing section removed due to ownership concerns
                        println!("TAK MESSAGE RECIEVED")
                    }
                    Err(e) => {
                        //let tak = tak::cotevent::CotEvent::parse_from_bytes(out_bytes.as_slice()).unwrap();
                        println!("Received TAK Error:{:?}", e.to_string());
                    }
                }
            }
        });
    }
}

fn broadcast_tak(socket_arc: Arc<socket2::Socket>, addr_arc: Arc<socket2::SockAddr>) {
    let cot = CoTEvent {
        cot_type: "a-f-A-C-OZ001-M-A".to_string(),
        // cot_type: "a-f-G-U-C".to_string(),
        uid: "example_UUID".to_string(),
        how: "m-g".to_string(),
        time: Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        start: Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        stale: (Utc::now() + Duration::minutes(2)).format("%Y-%m-%dT%H:%M:%SZ").to_string(), //120 seconds is default
        lat: 0.00,
        lon: 0.00,
        hae: 50.0,
        ce: 9999999.0,
        le: 9999999.0,
        spd: 10.0,
        brg: 0.0,
        battery_percentage: "100".to_string(),
        callsign: "Callsign".to_string(),
        group: CoTGroup {
            name: "Group".to_string(),
            role: "Role".to_string(),
        },
        intent: "Intent".to_string(),
        endpoint: "DEVICE_IP".to_string(),
        os: "Ubuntu".to_string(),
        device: "Legion".to_string(),
        version: "1.0.0".to_string(),
        platform: "Platform".to_string()
    };

    let xml = cot.to_xml();

    socket_arc.send_to(xml.as_bytes(), &addr_arc).expect("Couldn't Send TAK message");
    println!("Sent CoT message for : {}", cot.callsign);
}
//endregion

//region Init Methods4 ==============================================
fn set_host_parameters(ip: &str, port: &str) -> String {
    let mut host = String::with_capacity(128);
    host.push_str(ip);
    host.push_str(":");
    host.push_str(port);
    host
}

fn init_listener(local_addr: &str) -> socket2::Socket {
    println!(" initializing TAK listener on: {:?} ", local_addr);
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Option::from(Protocol::UDP)).unwrap();
    socket.set_nonblocking(true).expect("nonblocking Error");
    socket.set_reuse_address(true).expect("reuse addr Error");
    socket.set_ttl_v4(64).expect("can't set ttl");
    socket.set_broadcast(true).expect("can't set broadcast");
    socket
        .join_multicast_v4(
            &Ipv4Addr::from_str(MULTICAST_TAK_HOST).unwrap(),
            &Ipv4Addr::from_str(local_addr).unwrap(),
        )
        .expect("Could not join Oxygen multicast");
    let broadcast_ip_port = set_host_parameters(&MULTICAST_TAK_HOST, &MULTICAST_TAK_PORT);
    let address: SocketAddr = broadcast_ip_port.parse().unwrap();
    socket.bind(&address.into()).unwrap();
    socket
}

fn init_sender(local_addr: &str) -> socket2::Socket {
    println!("initializing sender: {:?}", local_addr);
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Option::from(Protocol::UDP)).unwrap();
    socket.set_reuse_address(true).expect("reuse addr Error");
    socket
    .set_multicast_ttl_v4(42)
    .expect("set_multicast_ttl_v4 call failed");
    socket
    .set_multicast_if_v4(
        &Ipv4Addr::from_str(local_addr).expect("set_multicast_if_v4 failed"),
    )
    .expect("set_multicast_if_v4 failed");

    let broadcast_ip_port = set_host_parameters(&MULTICAST_TAK_HOST, &MULTICAST_TAK_PORT);
    let address: SocketAddr = broadcast_ip_port.parse().unwrap();
    let address = address.into();
    socket.connect(&address).expect("TODO: panic message");
    socket
}
//endregion
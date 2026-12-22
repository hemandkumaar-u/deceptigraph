use quick_xml::events::Event;
use quick_xml::Reader;
use shared_core::{DeceptiError, NodeRole, Result, TopologyNode};

#[derive(Default)]
struct HostDraft {
    is_up: bool,
    ip: Option<String>,
    hostname: Option<String>,
    open_ports: Vec<u16>,
    pending_port: Option<u16>,
    pending_port_open: bool,
    max_cvss: f32,
}

impl HostDraft {
    fn finalize(mut self, index: usize) -> Option<TopologyNode> {
        if !self.is_up {
            return None;
        }
        let ip = self.ip?;
        self.open_ports.sort_unstable();
        self.open_ports.dedup();
        let hostname = self.hostname.unwrap_or_else(|| format!("host-{index}"));
        let role = classify_role(&ip, &hostname, &self.open_ports);
        let criticality = compute_criticality(role, &self.open_ports, self.max_cvss);
        let id = ip.replace(['.', ':'], "-");
        Some(TopologyNode {
            id,
            ip,
            hostname,
            role,
            open_ports: self.open_ports,
            max_cvss: (self.max_cvss * 10.0).round() / 10.0,
            criticality: (criticality * 100.0).round() / 100.0,
        })
    }
}

fn classify_role(ip: &str, hostname: &str, ports: &[u16]) -> NodeRole {
    let lower = hostname.to_ascii_lowercase();
    if lower.contains("db")
        || lower.contains("postgres")
        || lower.contains("vault")
        || lower.contains("sql")
        || lower.contains("core")
        || lower.contains("secret")
        || ports.contains(&5432)
        || ports.contains(&3306)
        || ports.contains(&8200)
    {
        return NodeRole::CrownJewel;
    }
    if lower.contains("jump")
        || lower.contains("bastion")
        || lower.contains("admin")
        || lower.contains("ops")
        || ports.contains(&2375)
        || ports.contains(&8443)
    {
        return NodeRole::JumpHost;
    }
    if lower.contains("edge")
        || lower.contains("gw")
        || lower.contains("gateway")
        || lower.contains("vpn")
        || lower.contains("dmz")
        || lower.contains("portal")
        || lower.contains("proxy")
        || ip.contains(".1.")
    {
        return NodeRole::Perimeter;
    }
    NodeRole::Workstation
}

fn compute_criticality(role: NodeRole, ports: &[u16], max_cvss: f32) -> f32 {
    let base = match role {
        NodeRole::Perimeter => 0.45,
        NodeRole::Workstation => 0.50,
        NodeRole::JumpHost => 0.78,
        NodeRole::CrownJewel => 0.96,
    };
    let port_bonus = if ports.contains(&5432) || ports.contains(&8200) || ports.contains(&2375) {
        0.04
    } else {
        0.0
    };
    let cvss_bonus = (max_cvss / 10.0) * 0.08;
    (base + port_bonus + cvss_bonus).clamp(0.1, 1.0)
}

fn extract_max_cvss(output: &str) -> f32 {
    let mut best = 0.0_f32;
    for token in output.split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '|') {
        if let Ok(val) = token.parse::<f32>() {
            if (0.0..=10.0).contains(&val) && token.contains('.') && val > best {
                best = val;
            }
        }
    }
    best
}

fn attr_value(event: &quick_xml::events::BytesStart<'_>, key: &[u8]) -> Option<String> {
    event
        .attributes()
        .flatten()
        .find(|attr| attr.key.as_ref() == key)
        .and_then(|attr| attr.unescape_value().ok())
        .map(|val| val.into_owned())
}

pub fn parse_nmap_xml(xml: &str) -> Result<Vec<TopologyNode>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut nodes = Vec::new();
    let mut current: Option<HostDraft> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                b"host" => current = Some(HostDraft::default()),
                b"port" => {
                    if let Some(host) = current.as_mut() {
                        host.pending_port = attr_value(e, b"portid").and_then(|p| p.parse().ok());
                        host.pending_port_open = false;
                    }
                }
                b"status" => {
                    if let Some(host) = current.as_mut() {
                        if attr_value(e, b"state").as_deref() == Some("up") {
                            host.is_up = true;
                        }
                    }
                }
                b"address" => {
                    if let Some(host) = current.as_mut() {
                        let addr_type = attr_value(e, b"addrtype");
                        if matches!(addr_type.as_deref(), Some("ipv4") | Some("ipv6") | None)
                            && host.ip.is_none()
                        {
                            host.ip = attr_value(e, b"addr");
                        }
                    }
                }
                b"hostname" => {
                    if let Some(host) = current.as_mut() {
                        if host.hostname.is_none() {
                            host.hostname = attr_value(e, b"name");
                        }
                    }
                }
                b"state" => {
                    if let Some(host) = current.as_mut() {
                        if attr_value(e, b"state").as_deref() == Some("open") {
                            host.pending_port_open = true;
                        }
                    }
                }
                b"script" => {
                    if let Some(host) = current.as_mut() {
                        if let Some(output) = attr_value(e, b"output") {
                            let cvss = extract_max_cvss(&output);
                            if cvss > host.max_cvss {
                                host.max_cvss = cvss;
                            }
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::Empty(ref e)) => match e.name().as_ref() {
                b"status" => {
                    if let Some(host) = current.as_mut() {
                        if attr_value(e, b"state").as_deref() == Some("up") {
                            host.is_up = true;
                        }
                    }
                }
                b"address" => {
                    if let Some(host) = current.as_mut() {
                        let addr_type = attr_value(e, b"addrtype");
                        if matches!(addr_type.as_deref(), Some("ipv4") | Some("ipv6") | None)
                            && host.ip.is_none()
                        {
                            host.ip = attr_value(e, b"addr");
                        }
                    }
                }
                b"hostname" => {
                    if let Some(host) = current.as_mut() {
                        if host.hostname.is_none() {
                            host.hostname = attr_value(e, b"name");
                        }
                    }
                }
                b"state" => {
                    if let Some(host) = current.as_mut() {
                        if attr_value(e, b"state").as_deref() == Some("open") {
                            host.pending_port_open = true;
                        }
                    }
                }
                b"script" => {
                    if let Some(host) = current.as_mut() {
                        if let Some(output) = attr_value(e, b"output") {
                            let cvss = extract_max_cvss(&output);
                            if cvss > host.max_cvss {
                                host.max_cvss = cvss;
                            }
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                b"port" => {
                    if let Some(host) = current.as_mut() {
                        if host.pending_port_open {
                            if let Some(port) = host.pending_port.take() {
                                host.open_ports.push(port);
                            }
                        } else {
                            host.pending_port = None;
                        }
                        host.pending_port_open = false;
                    }
                }
                b"host" => {
                    if let Some(host) = current.take() {
                        if let Some(node) = host.finalize(nodes.len() + 1) {
                            nodes.push(node);
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(err) => return Err(DeceptiError::XmlParse(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    if nodes.is_empty() {
        return Err(DeceptiError::EmptyTopology);
    }

    Ok(nodes)
}

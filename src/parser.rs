use ipnet::{IpNet, Ipv4Net, Ipv6Net};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

/// Parses IP network input from either:
/// 1. CIDR notation: "192.168.0.0/24", "2001:db8::/32"
/// 2. IP address and separate netmask: "192.168.0.0", Some("255.255.255.0")
/// 3. Single host IP without mask: "192.168.0.1" (defaults to /32 or /128)
pub fn parse_network_input(input: &str, netmask: Option<&str>) -> Result<IpNet, String> {
    let address = input.trim();

    if let Some(netmask) = netmask {
        return parse_with_netmask(address, netmask.trim());
    }

    if address.contains('/') {
        return IpNet::from_str(address)
            .map_err(|error| format!("Invalid CIDR prefix '{address}': {error}"));
    }

    // A bare address is a single host
    if let Ok(ip) = address.parse::<Ipv4Addr>() {
        return Ok(IpNet::V4(Ipv4Net::from(ip)));
    }
    if let Ok(ip) = address.parse::<Ipv6Addr>() {
        return Ok(IpNet::V6(Ipv6Net::from(ip)));
    }

    Err(format!(
        "Invalid IP or CIDR address '{address}'. Example valid inputs: 192.168.0.0/24, 10.0.0.1, 2001:db8::/32"
    ))
}

/// The netmask may be a dotted IPv4 mask, an IPv6 mask, or a prefix length ("24" or "/24").
fn parse_with_netmask(address: &str, netmask: &str) -> Result<IpNet, String> {
    if let (Ok(ip), Ok(mask)) = (address.parse::<Ipv4Addr>(), netmask.parse::<Ipv4Addr>()) {
        return Ipv4Net::with_netmask(ip, mask)
            .map(IpNet::V4)
            .map_err(|error| format!("Invalid IPv4 netmask '{netmask}': {error}"));
    }

    if let (Ok(ip), Ok(mask)) = (address.parse::<Ipv6Addr>(), netmask.parse::<Ipv6Addr>()) {
        return Ipv6Net::with_netmask(ip, mask)
            .map(IpNet::V6)
            .map_err(|error| format!("Invalid IPv6 netmask '{netmask}': {error}"));
    }

    if let Ok(prefix_len) = netmask.trim_start_matches('/').parse::<u8>() {
        let network = format!("{address}/{prefix_len}");
        return IpNet::from_str(&network)
            .map_err(|error| format!("Invalid network '{network}': {error}"));
    }

    Err(format!(
        "Could not parse IP '{address}' with netmask '{netmask}'"
    ))
}

use crate::types::{Ipv4CalculationResult, Ipv4SubnetInfo, MAX_DISPLAYED_SUBNETS};
use ipnet::Ipv4Net;
use std::net::Ipv4Addr;

/// Usable host count plus first and last usable address for a network.
/// A /32 is a single host and a /31 uses both addresses (RFC 3021).
fn usable_hosts(net: &Ipv4Net) -> (u64, Ipv4Addr, Ipv4Addr) {
    let network = net.network();
    let broadcast = net.broadcast();
    match net.prefix_len() {
        32 => (1, network, network),
        31 => (2, network, broadcast),
        prefix_len => {
            let total_addresses = 1u64 << (32 - prefix_len);
            (
                total_addresses - 2,
                Ipv4Addr::from(u32::from(network) + 1),
                Ipv4Addr::from(u32::from(broadcast) - 1),
            )
        }
    }
}

fn split_network(net: &Ipv4Net, new_prefix: u8) -> Result<Vec<Ipv4SubnetInfo>, String> {
    let subnets = net
        .subnets(new_prefix)
        .map_err(|error| format!("Failed to generate subnets: {error}"))?;

    Ok(subnets
        .take(MAX_DISPLAYED_SUBNETS)
        .enumerate()
        .map(|(index, subnet)| {
            let (usable_hosts, first_usable_host, last_usable_host) = usable_hosts(&subnet);
            Ipv4SubnetInfo {
                subnet_index: index + 1,
                cidr: subnet.to_string(),
                network_address: subnet.network(),
                broadcast_address: subnet.broadcast(),
                first_usable_host: Some(first_usable_host),
                last_usable_host: Some(last_usable_host),
                usable_hosts,
            }
        })
        .collect())
}

pub fn calculate_ipv4(
    net: &Ipv4Net,
    raw_input: &str,
    split_prefix: Option<u8>,
) -> Result<Ipv4CalculationResult, String> {
    let network_address = net.network();
    let netmask = net.netmask();
    let wildcard_mask = net.hostmask();
    let prefix_len = net.prefix_len();

    let total_addresses = 1u64 << (32 - prefix_len);
    let (usable_hosts, first_usable_host, last_usable_host) = usable_hosts(net);
    let host_range_note = match prefix_len {
        32 => Some("Single Host (/32)".to_string()),
        31 => Some(
            "RFC 3021 Point-to-Point Link (2 hosts, no dedicated network/broadcast)".to_string(),
        ),
        _ => None,
    };

    let (subnets, total_subnets_count) = match split_prefix {
        Some(new_prefix) => {
            if new_prefix <= prefix_len {
                return Err(format!(
                    "Split prefix /{new_prefix} must be greater than current prefix /{prefix_len}"
                ));
            }
            if new_prefix > 32 {
                return Err("Split prefix cannot exceed /32".to_string());
            }
            (
                Some(split_network(net, new_prefix)?),
                Some(1u64 << (new_prefix - prefix_len)),
            )
        }
        None => (None, None),
    };

    let integer_id = u32::from(network_address);

    Ok(Ipv4CalculationResult {
        input: raw_input.to_string(),
        input_ip: net.addr(),
        network_address,
        broadcast_address: net.broadcast(),
        netmask,
        wildcard_mask,
        prefix_len,
        total_addresses,
        usable_hosts,
        first_usable_host: Some(first_usable_host),
        last_usable_host: Some(last_usable_host),
        host_range_note,
        ip_class: classify_ipv4_class(network_address).to_string(),
        scope: classify_ipv4_scope(network_address).to_string(),
        ip_binary: format_ipv4_binary(network_address),
        netmask_binary: format_ipv4_binary(netmask),
        wildcard_binary: format_ipv4_binary(wildcard_mask),
        ip_hex: format!("0x{integer_id:08X}"),
        integer_id,
        subnets,
        total_subnets_count,
    })
}

pub fn format_ipv4_binary(ip: Ipv4Addr) -> String {
    let octets = ip.octets();
    format!(
        "{:08b}.{:08b}.{:08b}.{:08b}",
        octets[0], octets[1], octets[2], octets[3]
    )
}

fn classify_ipv4_class(ip: Ipv4Addr) -> &'static str {
    match ip.octets()[0] {
        0..=127 => "Class A (Default mask /8)",
        128..=191 => "Class B (Default mask /16)",
        192..=223 => "Class C (Default mask /24)",
        224..=239 => "Class D (Multicast)",
        _ => "Class E (Experimental / Reserved)",
    }
}

fn classify_ipv4_scope(ip: Ipv4Addr) -> &'static str {
    let [first, second, third, _] = ip.octets();

    match (first, second, third) {
        (10, _, _) => "Private Network (RFC 1918 10.0.0.0/8)",
        (172, 16..=31, _) => "Private Network (RFC 1918 172.16.0.0/12)",
        (192, 168, _) => "Private Network (RFC 1918 192.168.0.0/16)",
        (127, _, _) => "Loopback (RFC 1122 127.0.0.0/8)",
        (169, 254, _) => "Link-Local / APIPA (RFC 3927 169.254.0.0/16)",
        (100, 64..=127, _) => "Carrier-Grade NAT / CGNAT (RFC 6598 100.64.0.0/10)",
        (224..=239, _, _) => "Multicast (RFC 5771 224.0.0.0/4)",
        (192, 0, 2) => "Documentation TEST-NET-1 (RFC 5737 192.0.2.0/24)",
        (198, 51, 100) => "Documentation TEST-NET-2 (RFC 5737 198.51.100.0/24)",
        (203, 0, 113) => "Documentation TEST-NET-3 (RFC 5737 203.0.113.0/24)",
        (198, 18..=19, _) => "Benchmark Testing (RFC 2544 198.18.0.0/15)",
        (0, _, _) => "Current Network / This Host (RFC 1122 0.0.0.0/8)",
        _ if ip == Ipv4Addr::BROADCAST => "Limited Broadcast (RFC 919 255.255.255.255/32)",
        _ => "Public Internet Unicast",
    }
}

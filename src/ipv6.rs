use crate::display::format_with_commas;
use crate::types::{Ipv6CalculationResult, Ipv6SubnetInfo, MAX_DISPLAYED_SUBNETS};
use ipnet::Ipv6Net;
use std::net::Ipv6Addr;

fn last_address(net: &Ipv6Net) -> Ipv6Addr {
    Ipv6Addr::from(u128::from(net.network()) | u128::from(net.hostmask()))
}

fn split_network(net: &Ipv6Net, new_prefix: u8) -> Result<Vec<Ipv6SubnetInfo>, String> {
    let subnets = net
        .subnets(new_prefix)
        .map_err(|error| format!("Failed to generate subnets: {error}"))?;

    Ok(subnets
        .take(MAX_DISPLAYED_SUBNETS)
        .enumerate()
        .map(|(index, subnet)| Ipv6SubnetInfo {
            subnet_index: index + 1,
            cidr: subnet.to_string(),
            network_address: subnet.network(),
            first_address: subnet.network(),
            last_address: last_address(&subnet),
        })
        .collect())
}

pub fn calculate_ipv6(
    net: &Ipv6Net,
    raw_input: &str,
    split_prefix: Option<u8>,
) -> Result<Ipv6CalculationResult, String> {
    let network_address = net.network();
    let prefix_len = net.prefix_len();
    let host_bits = 128 - prefix_len;

    let host_range_note = match prefix_len {
        128 => Some("Single Host (/128)".to_string()),
        127 => Some("RFC 6164 Point-to-Point Inter-Router Link (2 addresses)".to_string()),
        64 => Some("Standard IPv6 Subnet (SLAAC / Interface ID: 64-bit)".to_string()),
        _ => None,
    };

    let (subnets, total_subnets_count) = match split_prefix {
        Some(new_prefix) => {
            if new_prefix <= prefix_len {
                return Err(format!(
                    "Split prefix /{new_prefix} must be greater than current prefix /{prefix_len}"
                ));
            }
            if new_prefix > 128 {
                return Err("Split prefix cannot exceed /128".to_string());
            }
            (
                Some(split_network(net, new_prefix)?),
                Some(format_power_of_two(new_prefix - prefix_len)),
            )
        }
        None => (None, None),
    };

    Ok(Ipv6CalculationResult {
        input: raw_input.to_string(),
        input_ip: net.addr(),
        network_address,
        compressed: network_address.to_string(),
        expanded: format_ipv6_expanded(network_address),
        netmask: net.netmask().to_string(),
        prefix_len,
        first_address: network_address,
        last_address: last_address(net),
        total_addresses_exponent: host_bits,
        total_addresses_formatted: format_total_addresses(host_bits),
        scope: classify_ipv6_scope(network_address).to_string(),
        host_range_note,
        subnets,
        total_subnets_count,
    })
}

pub fn format_ipv6_expanded(ip: Ipv6Addr) -> String {
    let segments = ip.segments();
    format!(
        "{:04x}:{:04x}:{:04x}:{:04x}:{:04x}:{:04x}:{:04x}:{:04x}",
        segments[0],
        segments[1],
        segments[2],
        segments[3],
        segments[4],
        segments[5],
        segments[6],
        segments[7]
    )
}

/// Formats 2^exponent exactly while it fits in a u64, otherwise as a power with an approximation.
fn format_power_of_two(exponent: u8) -> String {
    if exponent <= 64 {
        format!("{}", 1u128 << exponent)
    } else {
        format!("2^{exponent} (~{:.4e})", 2.0f64.powi(exponent.into()))
    }
}

/// Formats 2^host_bits with thousands separators. 2^128 does not fit in a u128, so it is written out.
fn format_total_addresses(host_bits: u8) -> String {
    match host_bits {
        0..=64 => format!("{} (2^{host_bits})", format_with_commas(1u128 << host_bits)),
        65..=127 => format!(
            "{} (2^{host_bits} ≈ {:.4e})",
            format_with_commas(1u128 << host_bits),
            2.0f64.powi(host_bits.into())
        ),
        _ => "340,282,366,920,938,463,463,374,607,431,768,211,456 (2^128 ≈ 3.4028e38)".to_string(),
    }
}

fn classify_ipv6_scope(ip: Ipv6Addr) -> &'static str {
    if ip == Ipv6Addr::LOCALHOST {
        return "Loopback (RFC 4291 ::1/128)";
    }
    if ip == Ipv6Addr::UNSPECIFIED {
        return "Unspecified (RFC 4291 ::/128)";
    }

    let segments = ip.segments();
    match segments {
        [0, 0, 0, 0, 0, 0xffff, _, _] => "IPv4-Mapped Address (RFC 4291 ::ffff:0:0/96)",
        [0, 0, 0, 0, 0, 0, _, _] => "IPv4-Compatible Address (RFC 4291 deprecated ::/96)",
        [0x0100, 0, 0, 0, _, _, _, _] => "Discard-Only (RFC 6666 100::/64)",
        [0x2001, 0x0db8, ..] => "Documentation (RFC 3849 2001:db8::/32)",
        [0x2001, 0, ..] => "Teredo Tunneling (RFC 4380 2001::/32)",
        [0x2001, 0x0002, ..] => "Benchmarking (RFC 5180 2001:2::/48)",
        [0x2001, second, ..] if second & 0xfff0 == 0x0020 => "ORCHIDv2 (RFC 7343 2001:20::/28)",
        [0x2002, ..] => "6to4 Transition (RFC 3056 2002::/16)",
        [first, ..] if first & 0xfe00 == 0xfc00 => "Unique Local Unicast / ULA (RFC 4193 fc00::/7)",
        [first, ..] if first & 0xffc0 == 0xfe80 => "Link-Local Unicast (RFC 4291 fe80::/10)",
        [first, ..] if first & 0xff00 == 0xff00 => "Multicast (RFC 4291 ff00::/8)",
        [first, ..] if first & 0xe000 == 0x2000 => "Global Unicast (RFC 3587 2000::/3)",
        _ => "Reserved / Unassigned",
    }
}
